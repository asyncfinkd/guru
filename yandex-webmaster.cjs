'use strict';
const crypto = require('node:crypto');
const { createKeychain } = require('./local-keychain.cjs');
// Keep Passport adapter revisions synchronized with this callback module's reload boundary.
const passport = require('./yandex-passport.cjs');
const {createConnections,managed}=require('./yandex-connections.cjs');
const ORIGIN = 'http://localhost:3000';
const CALLBACK = '/api/yandex-callback', START = CALLBACK+'?integration=webmaster&phase=start';
const PASSPORT_START = CALLBACK+'?integration=webmaster&phase=passport-launch';
const REDIRECT = ORIGIN + CALLBACK+'?integration=webmaster', PROVIDER = 'https://api.webmaster.yandex.net';
const PAGE = 100, LIMITS = Object.freeze({ inSearch: 1000, events: 300 });
const RECRAWL_BATCH_LIMIT = 20;
const digest = s => crypto.createHash('sha256').update(s).digest('hex');
const OAUTH_COOKIE='guru_webmaster_oauth';
const fail = code => Object.assign(new Error(code), { code });
const same = (a, b) => typeof a === 'string' && typeof b === 'string' && a.length === b.length && crypto.timingSafeEqual(Buffer.from(a), Buffer.from(b));
function site(raw) {
  let u; try { u = new URL(raw); } catch { throw fail('invalid_site'); }
  if (u.protocol !== 'https:' || u.username || u.password || u.port || !u.hostname.includes('.') || /^[\d.]+$/.test(u.hostname) || u.hostname.endsWith('.localhost') || u.search || u.hash || u.pathname !== '/') throw fail('invalid_site');
  return u.origin + '/';
}
function scope(input) {
  if (!input || typeof input.projectId !== 'string' || !/^[\w-]{1,180}$/.test(input.projectId)) throw fail('invalid_project');
  return { projectId: input.projectId, target: site(input.target) };
}
const DIRECT_OAUTH_CLIENT_ID='0e01043f75a840678a965001504ba56e';
const PASSPORT_OAUTH_SCOPES={...passport.OAUTH_SCOPE,webmaster:'webmaster:hostinfo webmaster:verify'};
const PASSPORT_OAUTH_ERRORS=new Set(['authorization_expired','authorization_denied','invalid_scope','invalid_state',
  'invalid_code','invalid_client','oauth_exchange_failed','oauth_invalid_tokens','oauth_callback_failed','changed_connection',
  'authorization_revoked','permission_missing','direct_access_required','account_identity_required','account_mismatch',
  'vault_locked_or_unavailable','vault_unavailable','vault_write_failed','vault_corrupt','vault_record_too_large',
  'api_schema','api_unavailable','network_unavailable','account_required','rate_limit']);
function createService({ vault = createKeychain(), request = fetch, now = Date.now, random = n => crypto.randomBytes(n).toString('base64url'), namespace = __dirname } = {}) {
  const prefix = digest(namespace) + ':webmaster:', configKey = prefix + 'application';
  const states = new Map(), tickets = new Map(), epochs = new Map(), jobs = new Map(), refreshes = new Map();
  const keyFor = s => prefix + digest(JSON.stringify([s.projectId, s.target]));
  const serviceKey = s => s.source==='wordstat' ? passport.wordstatKey(namespace,s.projectId) : s.source && s.source !== 'webmaster'
    ? prefix + s.source + ':' + digest(s.projectId) : keyFor(s);
  const passportCache = new Map(), passportAttempts = new Map(), archiveAttempts = new Map(), archiveReceipts = new Map();
  const epoch = key => epochs.get(key) || 0;
  const checked = (key, stamp) => { if (epoch(key) !== stamp) throw fail('changed_connection'); };
  const passportOAuth=new Map(), latestCentralOAuth=new Map();
  const centralOAuthKey=source=>prefix+'authorize:v2:'+source;
  const oauthIsCurrent=t=>!t.central||latestCentralOAuth.get(t.source)===t.attempt&&passportOAuth.get(oauthKey(t))?.attempt===t.attempt;
  const oauthKey=s=>passport.hash([s.source,s.projectId,s.target]);
  function oauthOutcome(t,status,error=''){
    const item=t?.central?passportOAuth.get(oauthKey(t)):null;
    if(item&&item.attempt===t?.attempt&&(error!=='authorization_expired'||['prepared','started'].includes(item.status)))
      Object.assign(item,{status,error,checkedAt:new Date(now()).toISOString()});
  }
  function prune() {
    for(const [k,v]of states)if(v.until<now()){oauthOutcome(v,'failed','authorization_expired');states.delete(k);}
    for(const [k,v]of tickets)if(v.until<now()){oauthOutcome(v,'failed','authorization_expired');tickets.delete(k);}
    for(const [k,v]of passportOAuth)if(v.forgetAt<now())passportOAuth.delete(k);
  }
  async function locked(key, fn) {
    const previous = jobs.get(key) || Promise.resolve();
    const job = previous.catch(() => {}).then(fn); jobs.set(key, job);
    try { return await job; } finally { if (jobs.get(key) === job) jobs.delete(key); }
  }
  // Share concurrent identical operations before acquiring the connection lock.
  function oneRequest(key, task) {
    if(jobs.has(key))return jobs.get(key);
    const job=Promise.resolve().then(task);jobs.set(key,job);
    return job.finally(()=>{if(jobs.get(key)===job)jobs.delete(key);});
  }
  const connections=createConnections({vault,prefix,locked,now,random});
  const legacyCredentialShared=async(source,key)=>(await connections.account(source))?.credentialKey===key;
  function connectionCurrent(record,target) {
    const age=now()-record?.verifiedAt;
    return record?.state==='connected'&&record.target===target&&Number.isSafeInteger(record.userId)&&typeof record.hostId==='string'&&record.hostId&&Number.isFinite(age)&&age>=0&&age<300000&&record.tokens?.expiresAt>now()+60000;
  }
  async function webmasterContext(s){
    const req={...s,source:'webmaster'};
    const binding=await connections.binding(req);
    if(!binding||binding.area.target!==s.target)return null;
    const account=await connections.account('webmaster');
    const legacy=await vault.get(keyFor(s));
    const legacyCanWrite=!!legacy?.tokens && String(legacy.userId)===binding.principal &&
      legacy.hostId===binding.resource.id && legacy.target===s.target && legacy.clientId===account?.clientId;
    return {account,binding,scope:req,legacyCanWrite};
  }
  function webmasterContextPublic(ctx){
    const state=!ctx.account?.record?.tokens?'reauthorize':ctx.binding.access==='available'?'connected':'connection_error';
    return {...publicRecord({clientId:ctx.account?.clientId,connectionId:ctx.binding.id,
      state,userId:Number(ctx.binding.principal),hostId:ctx.binding.resource.id,verifiedAt:Date.parse(ctx.binding.checkedAt)}),
      sharedAccount:true,sharedReadOnly:!ctx.legacyCanWrite};
  }
  async function checkBoundWebmaster(ctx){
    const a=await connections.account('webmaster'), b=await connections.binding(ctx.scope);
    if(a?.connectionId!==ctx.account?.connectionId||b?.id!==ctx.binding.id||!a?.record?.tokens||
       a.principal.id!==b.principal)throw fail('changed_connection');
    return {a,b};
  }
  async function check(input) {
    const s=scope(input), shared=await webmasterContext(s),key=shared?.account?.key||keyFor(s);
    const audit=input.audit===true;
    return oneRequest(keyFor(s)+(audit?':setup-audit':':check'),()=>locked(key,async()=>{
      const config=await vault.get(configKey),stamp=epoch(key),linked=shared?await checkBoundWebmaster(shared):null;
      const record=linked?.a.record||await vault.get(key);
      if(!config||!record?.tokens)throw fail('authorization_required');
      const cached=input.force!==true&&(linked?now()-Date.parse(linked.b.checkedAt)<300000&&linked.b.access==='available':connectionCurrent(record,s.target));
      const holder={record};
      let path;
      if(linked){
        path='/v4/user/'+linked.b.principal+'/hosts/'+encodeURIComponent(linked.b.resource.id);
        if(!cached){
          const proof=await getApi(path+'/verification',key,holder,stamp);
          if(proof.verification_state!=='VERIFIED')throw fail('host_not_verified');
          await connections.noteAccess(shared.scope,linked.b,'available');
        }
      }else path=cached?'/v4/user/'+record.userId+'/hosts/'+encodeURIComponent(record.hostId):await identify(key,holder,stamp,s.target);
      const setupAudit=audit?await readSetupAudit(path,key,holder,stamp,s.target):undefined;
      checked(key,stamp);
      if(shared)await checkBoundWebmaster(shared);
      const value=shared?webmasterContextPublic(await webmasterContext(s)):publicRecord(holder.record);
      if(value.status!=='connected')throw fail('authorization_revoked');
      return {...value,...s,cached:!!cached,checkedAt:new Date(value.verifiedAt).toISOString(),...(setupAudit?{setupAudit}:{})};
    }));
  }
  async function readSetupAudit(path, key, holder, stamp, target) {
    const read = async (suffix, select) => {
      try { return { status: 'data', ...select(await getApi(path + suffix, key, holder, stamp)) }; }
      catch (e) {
        if (['authorization_revoked', 'changed_connection'].includes(e.code)) throw e;
        return { status: 'unavailable', error: e.code || 'api_schema' };
      }
    };
    const diagnostics = await read('/diagnostics', data => {
      if (!data.problems || typeof data.problems !== 'object' || Array.isArray(data.problems)) throw fail('api_schema');
      const entries = Object.entries(data.problems);
      if (entries.some(([code, item]) => !/^[A-Z][A-Z_0-9]{0,79}$/.test(code) ||
          !['PRESENT', 'ABSENT', 'UNDEFINED'].includes(item?.state))) throw fail('api_schema');
      const problems = entries.filter(([, item]) => item.state === 'PRESENT');
      return { issues: problems.slice(0, 100).map(([code, item]) => ({
        code, severity: /^[A-Z_]{1,30}$/.test(item.severity || '') ? item.severity : '',
      })), incomplete: !entries.length || entries.some(([, item]) => item.state === 'UNDEFINED') || problems.length > 100 };
    });
    const sitemaps = await read('/sitemaps?limit=100', data => {
      if (!Array.isArray(data.sitemaps)) throw fail('api_schema');
      const files = data.sitemaps.slice(0, 100).map(item => {
        const url = pageUrl(item?.sitemap_url, target);
        if (!url || !item.sitemap_id) return null;
        const readAt = Date.parse(item.last_access_date);
        return {
          url, checkedAt: Number.isFinite(readAt) ? new Date(readAt).toISOString() : '',
          errors: Number.isSafeInteger(item.errors_count) && item.errors_count >= 0 ? item.errors_count : null,
        };
      });
      return { files: files.filter(Boolean), incomplete: data.sitemaps.length >= 100 || files.includes(null) };
    });
    return { diagnostics, sitemaps };
  }
  async function providerResponse(url, { tsv = false, preciseIds = false, ...options } = {}) {
    let response, data;
    try {
      response = await request(url, { ...options, redirect: 'error', cache: 'no-store', signal: AbortSignal.timeout(12000) });
      if (!response.body) throw fail('invalid_response');
      const reader = response.body.getReader(); let size = 0; const chunks = [];
      try { for (;;) { const { done, value } = await reader.read(); if (done) break; size += value.length; if (size > 1048576) throw fail('response_too_large'); chunks.push(Buffer.from(value)); } }
      finally { await reader.cancel().catch(() => {}); }
      const body = Buffer.concat(chunks).toString('utf8');
      if (tsv && response.status === 200) data = body;
      else { try { data = body ? JSON.parse(body,preciseIds ? function(key,value,context){
        const identifier=/^(?:Id|ClientId|CampaignId|AdGroupId|AdId)$/.test(key);
        const largeArrayInteger=Array.isArray(this)&&typeof value==='number'&&!Number.isSafeInteger(value);
        return (identifier||largeArrayInteger)&&/^\d+$/.test(context?.source||'')?context.source:value;
      } : undefined) : {}; } catch { data = {}; } }
    } catch (e) { throw fail(e.code === 'response_too_large' ? e.code : 'network_unavailable'); }
    return { status: response.status, data, retryAfter: Number(response.headers.get('retryIn') || response.headers.get('Retry-After')) || 0 };
  }
  const json = providerResponse;
  const directSecretKey=prefix+'direct:oauth-client:v1:'+DIRECT_OAUTH_CLIENT_ID;
  const validDirectSecret=value=>typeof value==='string'&&/^[!-~]{16,512}$/.test(value);
  async function setDirectClientSecret(secret){
    if(!validDirectSecret(secret))throw fail('invalid_direct_client_secret');
    await vault.set(directSecretKey,{clientId:DIRECT_OAUTH_CLIENT_ID,secret});
  }
  async function directRefreshSecret(record){
    if(record.source!=='direct'||record.clientId!==DIRECT_OAUTH_CLIENT_ID)return null;
    const saved=await vault.get(directSecretKey);
    if(!saved||saved.clientId!==DIRECT_OAUTH_CLIENT_ID||!validDirectSecret(saved.secret))
      throw fail('direct_oauth_secret_required');
    return saved.secret;
  }
  async function tokens(params, requiredScope = 'webmaster:hostinfo') {
    const { status, data } = await json('https://oauth.yandex.ru/token', { method: 'POST', headers: { 'Content-Type': 'application/x-www-form-urlencoded' }, body: new URLSearchParams(params).toString() });
    if (status !== 200 || data.error) throw fail(data.error === 'invalid_grant' ? 'authorization_revoked' : data.error === 'invalid_client' ? 'invalid_client' : data.error==='invalid_scope'?'invalid_scope':'oauth_exchange_failed');
    if (typeof data.access_token !== 'string' || typeof data.refresh_token !== 'string' || !data.access_token || !data.refresh_token || !Number.isFinite(data.expires_in) || data.expires_in <= 0 || data.token_type !== 'bearer') throw fail('oauth_invalid_tokens');
    if (typeof data.scope==='string' && !requiredScope.split(/\s+/).every(value=>data.scope.split(/\s+/).includes(value))) throw fail('permission_missing');
    return { access: data.access_token, refresh: data.refresh_token, expiresAt: now() + data.expires_in * 1000 };
  }
  async function refresh(key, record, stamp, force = false, persist = true) {
    if (!force && record.tokens.expiresAt > now() + 60000) return record;
    const refreshKey=key+':'+digest(record.tokens.refresh)+':'+persist;
    if (refreshes.has(refreshKey)) return refreshes.get(refreshKey);
    const job = (async () => {
      try {
        const secret = await directRefreshSecret(record);
        const next = { ...record, tokens: await tokens({ grant_type: 'refresh_token', refresh_token: record.tokens.refresh,
          client_id: record.clientId, ...(secret?{client_secret:secret}:{}) }, passport.OAUTH_SCOPE[record.source]) };
        checked(key, stamp); if(persist)await vault.set(key, next); checked(key, stamp); return next;
      } catch (e) {
        if (persist && e.code === 'authorization_revoked') { checked(key, stamp); await vault.set(key, { ...record, state: 'reauthorize', tokens: null }); }
        throw e;
      }
    })();
    refreshes.set(refreshKey, job); try { return await job; } finally { if (refreshes.get(refreshKey) === job) refreshes.delete(refreshKey); }
  }
  async function apiResponse(path, key, holder, stamp, options = {}) {
    const send = () => {
      checked(key, stamp);
      return json(PROVIDER + path, { ...options, headers: { ...options.headers, Authorization: 'OAuth ' + holder.record.tokens.access, Accept: 'application/json' } });
    };
    checked(key, stamp); holder.record = await refresh(key, holder.record, stamp, false, !holder.transient);
    let r = await send();
    if (r.status === 401) {
      holder.record = await refresh(key, holder.record, stamp, true, !holder.transient);
      r = await send();
      if (r.status === 401) { checked(key,stamp);if(!holder.transient)await vault.set(key, { ...holder.record, state: 'reauthorize', tokens: null }); throw fail('authorization_revoked'); }
    }
    return r;
  }
  async function getApi(path, key, holder, stamp) {
    const r = await apiResponse(path, key, holder, stamp);
    checked(key, stamp);
    if (r.status !== 200) {
      const code = r.data?.error_code;
      if (['HOST_NOT_INDEXED', 'HOST_NOT_LOADED'].includes(code)) throw fail('no_statistics');
      if (code === 'HOST_NOT_VERIFIED') throw fail('host_not_verified');
      throw fail(r.status === 403 ? 'permission_missing' : r.status === 429 ? 'rate_limit' : 'api_unavailable');
    }
    return r.data;
  }
  async function identify(key, holder, stamp, target) {
    const user = await getApi('/v4/user', key, holder, stamp);
    if (!Number.isSafeInteger(user.user_id) || user.user_id <= 0) throw fail('api_schema');
    const base = '/v4/user/' + user.user_id;
    const list = await getApi(base + '/hosts', key, holder, stamp);
    if (!Array.isArray(list.hosts)) throw fail('api_schema');
    const host = list.hosts.find(h => { try { return site(h.ascii_host_url) === target; } catch { return false; } });
    if (!host || typeof host.host_id !== 'string' || !host.host_id || host.host_id.length > 512) throw fail('host_not_found');
    if (host.verified !== true) throw fail('host_not_verified');
    const path = base + '/hosts/' + encodeURIComponent(host.host_id);
    const verified = await getApi(path + '/verification', key, holder, stamp);
    if (verified.verification_state !== 'VERIFIED') throw fail('host_not_verified');
    const record = { ...holder.record, state: 'connected', userId: user.user_id, hostId: host.host_id, verifiedAt: now() };
    checked(key, stamp); if(!holder.transient)await vault.set(key, record); holder.record = record;
    return path;
  }
  function publicRecord(record) {
    return record ? { status: record.state, clientId:record.clientId,connectionId:record.connectionId||'', userId: record.userId || null, hostId: record.hostId || null, verifiedAt: record.verifiedAt || null } : { status: 'disconnected' };
  }
  async function status(input) {
    const s=scope(input),key=keyFor(s);
    const [config,record,shared]=await Promise.all([vault.get(configKey),vault.get(key),webmasterContext(s)]);
    const value=shared?webmasterContextPublic(shared):publicRecord(record);
    return {...value,...(!shared&&await legacyCredentialShared('webmaster',key)?{sharedAccount:true,sharedReadOnly:false}:{}),
      configured:!!config,clientId:value.clientId||config?.clientId||'',redirectUri:REDIRECT,projectId:s.projectId,target:s.target};
  }
  async function configure(input) {
    if (!/^[a-f\d]{32}$/i.test(input.clientId || '') || input.clientId.toLowerCase()===DIRECT_OAUTH_CLIENT_ID)
      throw fail('invalid_client_id');
    if (input.applicationType !== 'user-authorization' || input.redirectUri !== REDIRECT) throw fail('unsupported_application');
    return locked(configKey,async()=>{const old = await vault.get(configKey);
    const ids=[...new Set([...(old?.ids||[]),...(old?.clientId?[old.clientId]:[]),input.clientId])];if(ids.length>20)throw fail('application_limit');
    await vault.set(configKey, { clientId: input.clientId, ids }); return { configured: true, redirectUri: REDIRECT };});
  }
  async function prepare(input, source = 'webmaster', central=false) {
    const create=async()=>{
      const s = { ...scope(input), source };
      let clientId;
      if(central&&source==='direct'){
        if(input.clientId&&input.clientId!==DIRECT_OAUTH_CLIENT_ID)throw fail('invalid_client_id');
        clientId=DIRECT_OAUTH_CLIENT_ID;
      }else{
        const config=await vault.get(configKey);
        if(!config)throw fail('client_not_configured');
        if(!central&&await legacyCredentialShared(source,serviceKey(s)))throw fail('shared_read_only');
        const previous=central?await connections.account(source):await vault.get(serviceKey(s));
        clientId=input.clientId||previous?.clientId||config.clientId;
        if(typeof clientId!=='string'||clientId.toLowerCase()===DIRECT_OAUTH_CLIENT_ID||
          ![...(config.ids||[]),config.clientId].includes(clientId))throw fail('invalid_client_id');
        if(central&&previous?.clientId&&clientId!==previous.clientId)throw fail('account_mismatch');
      }
      prune(); if (tickets.size + states.size >= 20) throw fail('authorization_busy');
      const ticket = random(32), attempt=central?random(18):'';
      const until=now()+120000;
      tickets.set(digest(ticket),{...s,clientId,central,attempt,until});
      if(central){
        const prior=latestCentralOAuth.get(source);
        if(prior)for(const item of passportOAuth.values())if(item.attempt===prior&&['prepared','started'].includes(item.status))
          Object.assign(item,{status:'failed',error:'changed_connection',checkedAt:new Date(now()).toISOString()});
        latestCentralOAuth.set(source,attempt);
        passportOAuth.set(oauthKey(s),{attempt,status:'prepared',error:'',checkedAt:new Date(now()).toISOString(),forgetAt:now()+1200000});
        while(passportOAuth.size>128)passportOAuth.delete(passportOAuth.keys().next().value);
      }
      return {startUrl:ORIGIN+(central?PASSPORT_START:START)+'&ticket='+encodeURIComponent(ticket),...(central?{expiresAt:until,attemptId:attempt}:{})};
    };
    return central?locked(centralOAuthKey(source),create):create();
  }
  function passportLaunchReady(ticket) {
    prune();
    const t=tickets.get(digest(ticket));
    return !!t?.central&&oauthIsCurrent(t);
  }
  function begin(ticket, central) {
    prune(); const keyHash=digest(ticket || ''); const t=tickets.get(keyHash);
    if(!t||central!==undefined&&t.central!==central)throw fail('authorization_expired');
    tickets.delete(keyHash);
    if(!oauthIsCurrent(t))throw fail('authorization_expired');
    const key = t.central?centralOAuthKey(t.source):serviceKey(t), stamp = epoch(key) + 1; epochs.set(key, stamp);
    oauthOutcome(t,'started');
    const state = random(32), verifier = random(48), binding = random(32);
    states.set(digest(state), { ...t, key, stamp, verifier, binding: digest(binding), until: now() + 600000 });
    const url = new URL('https://oauth.yandex.ru/authorize');
    for (const [k, v] of Object.entries({ response_type: 'code', client_id: t.clientId, redirect_uri: REDIRECT, scope: (t.central?PASSPORT_OAUTH_SCOPES[t.source]:passport.OAUTH_SCOPE[t.source]) || 'webmaster:hostinfo', state, code_challenge: crypto.createHash('sha256').update(verifier).digest('base64url'), code_challenge_method: 'S256' })) url.searchParams.set(k, v);
    return { url: url.href, binding, cookieName:oauthCookieName(state) };
  }
  // Independent Passport sources can be authorized in tabs of the same
  // browser. Keep the existing cookie for the standalone Webmaster flow.
  function oauthCookieName(state) {
    const key=digest(state||'');
    return states.get(key)?.central?OAUTH_COOKIE+'_'+key.slice(0,32):OAUTH_COOKIE;
  }
  async function callback(params, binding) {
    prune(); const state = params.get('state'), t = states.get(digest(state || ''));
    if(!t)throw fail('invalid_state');
    if(!same(t.binding,digest(binding||''))){
      oauthOutcome(t,'failed','invalid_state');
      throw fail('invalid_state');
    }
    states.delete(digest(state));
    try{
      checked(t.key,t.stamp);
      if(!oauthIsCurrent(t))throw fail('changed_connection');
      const providerError=params.get('error');
      if(providerError)throw fail(!t.central||providerError==='access_denied'?'authorization_denied':
        providerError==='invalid_scope'?'invalid_scope':providerError==='invalid_client'?'invalid_client':'oauth_callback_failed');
      const code=params.get('code');
      if(!code||code.length>2048)throw fail('invalid_code');
      const result=await locked(t.key,async()=>{
      checked(t.key,t.stamp);
      if(!oauthIsCurrent(t))throw fail('changed_connection');
      if(t.central&&t.source==='direct'){
        if(t.clientId!==DIRECT_OAUTH_CLIENT_ID)throw fail('changed_connection');
      }else{
        const config=await vault.get(configKey);
        if(t.clientId.toLowerCase()===DIRECT_OAUTH_CLIENT_ID||![...(config?.ids||[]),config?.clientId].includes(t.clientId))
          throw fail('changed_connection');
      }
      if(!t.central&&await legacyCredentialShared(t.source,t.key))throw fail('shared_read_only');
      const issued = await tokens({ grant_type: 'authorization_code', code, client_id: t.clientId, redirect_uri: REDIRECT, code_verifier: t.verifier }, t.central?PASSPORT_OAUTH_SCOPES[t.source]:passport.OAUTH_SCOPE[t.source]);
      checked(t.key, t.stamp);
      if(t.central){
        const record={source:t.source,clientId:t.clientId,tokens:issued,connectionId:random(18),state:'checking'};
        const holder={record,transient:true};
        record.principal=await principal(t.source,authorizedRead(t.source,t.key,holder,t.stamp));
        checked(t.key,t.stamp);
        if(!oauthIsCurrent(t))throw fail('changed_connection');
        const installed=await connections.putAccount(t.source,{...holder.record,principal:record.principal});
        return {...publicRecord(installed),source:t.source,central:true};
      }
      if (t.source && t.source !== 'webmaster') {
        // Separate grants per service. The callback never declares a resource
        // verified and never starts statistics collection.
        const record = { projectId:t.projectId, source:t.source, clientId:t.clientId, tokens:issued,
          connectionId:random(18), state:'checking' };
        await vault.set(t.key,record); checked(t.key,t.stamp);
        return { ...publicRecord(record), source:t.source };
      }
      const holder = { transient:true,record: { ...scope(t), clientId: t.clientId, connectionId:random(18),state: 'checking', tokens: issued } };
      // Preserve an existing working connection until replacement tokens are stored.
      const previous = await vault.get(t.key);
      try { await identify(t.key, holder, t.stamp, t.target);checked(t.key,t.stamp);await vault.set(t.key,holder.record); }
      catch (e) { if (epoch(t.key) === t.stamp && holder.record.tokens && !previous?.tokens) await vault.set(t.key, { ...holder.record, state: e.code === 'authorization_revoked'?'reauthorize':e.code === 'host_not_found' ? 'host_not_found' : e.code === 'host_not_verified' ? 'host_not_verified' : 'connection_error',...(e.code==='authorization_revoked'?{tokens:null}:{}) }); throw e; }
      return publicRecord(holder.record);
      });
      oauthOutcome(t,'authorized');
      return result;
    }catch(e){
      oauthOutcome(t,'failed',PASSPORT_OAUTH_ERRORS.has(e.code)?e.code:'oauth_callback_failed');
      throw e;
    }
  }
  const word = v => typeof v === 'string' && /^[A-Z0-9_]{1,64}$/.test(v) ? v : '';
  const isoDate = v => typeof v === 'string' && v.length < 64 && Number.isFinite(Date.parse(v)) ? v : '';
  function pageUrl(value, target) { try { const u = new URL(value); return u.origin === new URL(target).origin && !u.username && !u.password ? u.href.slice(0,2048) : ''; } catch { return ''; } }
  // Official paged lists: limit<=100, offset, total count. Bounded to protect quota and storage.
  async function paged(path, key, holder, stamp, max) {
    const items = []; let count = null, error = '';
    for (let offset = 0; offset < max; offset += PAGE) {
      let raw;
      try { raw = await getApi(path + '?offset=' + offset + '&limit=' + PAGE, key, holder, stamp); }
      catch (e) { if (!offset || ['authorization_revoked','changed_connection'].includes(e.code)) throw e; error = e.code || 'api_unavailable'; break; }
      if (!Array.isArray(raw.samples) || raw.samples.length > PAGE || (raw.count !== undefined && (!Number.isSafeInteger(raw.count) || raw.count < 0))) throw fail('api_schema');
      if (Number.isSafeInteger(raw.count)) count = raw.count;
      items.push(...raw.samples);
      if (raw.samples.length < PAGE || (count !== null && offset + PAGE >= count)) return { items, count: count ?? items.length, complete: count === null || items.length >= count, error };
    }
    return { items, count: count ?? items.length, complete: false, error: error || 'limit_reached' };
  }
  async function searchPages(base, key, holder, stamp, target) {
    const part = async task => { try { return { value: await task() }; } catch (e) { if (['authorization_revoked','changed_connection'].includes(e.code)) throw e; return { error: e.code || 'api_unavailable' }; } };
    const list = await paged(base + '/search-urls/in-search/samples', key, holder, stamp, LIMITS.inSearch);
    const values = [...new Set(list.items.map(v => pageUrl(v?.url, target)).filter(Boolean))];
    const summary = await part(async () => { const r = await getApi(base + '/summary', key, holder, stamp), n = v => Number.isSafeInteger(v) && v >= 0 ? v : null;
      return { searchable: n(r.searchable_pages_count), excluded: n(r.excluded_pages_count), sqi: n(r.sqi), problems: Object.fromEntries(['FATAL','CRITICAL','POSSIBLE_PROBLEM','RECOMMENDATION'].map(k => [k, n(r.site_problems?.[k])])) }; });
    const events = await part(async () => {
      const r = await paged(base + '/search-urls/events/samples', key, holder, stamp, LIMITS.events), latest = new Map();
      for (const v of r.items) {
        const url = pageUrl(v?.url, target), event = ['APPEARED_IN_SEARCH','REMOVED_FROM_SEARCH'].includes(v?.event) ? v.event : '', date = typeof v?.event_date === 'string' && v.event_date.length < 64 ? v.event_date : '';
        if (!url || !event || (latest.has(url) && Date.parse(latest.get(url).date) >= Date.parse(date))) continue;
        latest.set(url, { url, event, date, status: word(v.excluded_url_status), httpCode: Number.isInteger(v.bad_http_status) ? v.bad_http_status : null, targetUrl: pageUrl(v.target_url, target) });
      }
      return { items: [...latest.values()], count: r.count, fetched: r.items.length, complete: r.complete, error: r.error };
    });
    return { values, extra: { count: list.count, fetched: list.items.length, complete: list.complete && !list.error, ...(list.error ? { partialError: list.error } : {}),
      summary: summary.value || null, ...(summary.error ? { summaryError: summary.error } : {}), events: events.value || null, ...(events.error ? { eventsError: events.error } : {}), limits: { inSearch: LIMITS.inSearch, events: LIMITS.events, page: PAGE } } };
  }
  async function data(input) {
    const s=scope(input),shared=await webmasterContext(s),key=shared?.account?.key||keyFor(s);
    const ids=input.stepIds===undefined?['s31','s32','s33']:input.stepIds;
    if(!Array.isArray(ids)||!ids.length||ids.length>3||new Set(ids).size!==ids.length||ids.some(id=>!['s31','s32','s33'].includes(id)))throw fail('invalid_steps');
    return oneRequest(keyFor(s)+':data:'+ids.slice().sort().join(','),()=>locked(key, async () => {
      const stamp=epoch(key);
      const config=await vault.get(configKey), linked=shared?await checkBoundWebmaster(shared):null, record=linked?.a.record||await vault.get(key);
      if (!record?.tokens || !config) throw fail('authorization_required');
      const holder={record};let base;
      const current=connectionCurrent(record,s.target);
      try{base=linked?'/v4/user/'+linked.b.principal+'/hosts/'+encodeURIComponent(linked.b.resource.id):current?'/v4/user/'+record.userId+'/hosts/'+encodeURIComponent(record.hostId):await identify(key,holder,stamp,s.target);}catch(e){if(!linked&&['host_not_found','host_not_verified'].includes(e.code)){checked(key,stamp);await vault.set(key,{...holder.record,state:e.code});}throw e;}const steps={};
      const paths = { s31: '/search-urls/in-search/samples', s32: '/important-urls', s33: '/search-queries/all/history?query_indicator=TOTAL_SHOWS&query_indicator=TOTAL_CLICKS&query_indicator=AVG_SHOW_POSITION&device_type_indicator=ALL' };
      for (const id of ids) {
        const path=paths[id];
        try {
          const raw = id === 's31' ? await searchPages(base, key, holder, stamp, s.target) : await getApi(base + path, key, holder, stamp);
          let values, extra = {};
          if (id === 's31') { values = raw.values; extra = raw.extra; }
          if (id === 's32') { if (!Array.isArray(raw.urls)) throw fail('api_schema'); values = raw.urls.map(v => ({ url: pageUrl(v.url,s.target), searchable: typeof v.search_status?.searchable === 'boolean' ? v.search_status.searchable : null, httpCode: Number.isInteger(v.indexing_status?.http_code) ? v.indexing_status.http_code : null, excludedStatus: word(v.search_status?.excluded_url_status), targetUrl: pageUrl(v.search_status?.target_url,s.target), badHttpStatus: Number.isInteger(v.search_status?.bad_http_status) ? v.search_status.bad_http_status : null, lastAccess: isoDate(v.search_status?.last_access), accessDate: isoDate(v.indexing_status?.access_date) })).filter(v => v.url); }
          if (id === 's33') { if (!raw.indicators || typeof raw.indicators !== 'object') throw fail('api_schema'); values = Object.fromEntries(['TOTAL_SHOWS','TOTAL_CLICKS','AVG_SHOW_POSITION'].map(k => [k, (Array.isArray(raw.indicators[k]) ? raw.indicators[k] : []).filter(v => typeof v.date === 'string' && v.date.length < 64 && Number.isFinite(v.value)).map(v => ({ date:v.date,value:v.value }))])); }
          const hasData = id === 's33' ? Object.values(values).some(v=>v.length) : values.length > 0 || id === 's31' && extra.summary?.searchable > 0;
          steps[id] = { status: hasData ? 'data' : 'no_statistics', values, ...extra, source: PROVIDER + base + path, checkedAt: new Date(now()).toISOString(), coverage: id === 's31' ? (extra.complete ? 'in-search-complete' : 'in-search-partial') : id === 's33' ? 'site-all-regions-all-devices-last-week' : 'monitored-pages' };
        } catch (e) { if (['authorization_revoked','changed_connection'].includes(e.code)) throw e; steps[id] = { status: e.code === 'no_statistics' ? 'no_statistics' : 'connection_error', error: e.code, source: PROVIDER + base + path, checkedAt: new Date(now()).toISOString() }; }
      }
      checked(key, stamp); if(shared)await checkBoundWebmaster(shared); return { ...(shared?webmasterContextPublic(shared):publicRecord(holder.record)), projectId: s.projectId, target: s.target, steps, requestedSteps:ids, checkedAt:new Date(now()).toISOString() };
    }));
  }
  async function recrawl(input) {
    const s=scope(input),key=keyFor(s),stamp=epoch(key);
    // Keep the pre-existing scoped Gate 2 action for legacy installations.
    const shared=await webmasterContext(s);
    if(shared&&!shared.legacyCanWrite)throw fail('shared_read_only');
    const { connectionId } = input;
    if (typeof connectionId !== 'string' || !connectionId || connectionId.length > 128) throw fail('changed_connection');
    if (!Array.isArray(input.urls) || !input.urls.length || input.urls.length > RECRAWL_BATCH_LIMIT) throw fail('invalid_recrawl_urls');
    const urls = [...new Set(input.urls.map(value => {
      if (typeof value !== 'string' || !value || value.length > 2048) throw fail('invalid_recrawl_urls');
      let url; try { url = new URL(value); } catch { throw fail('invalid_recrawl_urls'); }
      if (url.protocol !== 'https:' || url.origin + '/' !== s.target || url.username || url.password ||
          url.href.includes('#') || url.href.length > 2048) throw fail('invalid_recrawl_urls');
      return url.href;
    }))];
    const signature = digest(JSON.stringify([stamp, connectionId, [...urls].sort()]));
    return oneRequest(key + ':recrawl:' + signature, () => locked(key, async () => {
      const record = await vault.get(key);
      checked(key, stamp);
      if (!record?.tokens) throw fail('authorization_required');
      if(shared){
        const latest=await webmasterContext(s);
        if(!latest?.legacyCanWrite||latest.binding.id!==shared.binding.id||connectionId!==shared.binding.id)
          throw fail('changed_connection');
      }else if(record.connectionId!==connectionId)throw fail('changed_connection');
      const holder = { record };
      const base = connectionCurrent(record, s.target)
        ? '/v4/user/' + record.userId + '/hosts/' + encodeURIComponent(record.hostId)
        : await identify(key, holder, stamp, s.target);
      const deadline = now() + 45000;
      const validQuota = value => Number.isSafeInteger(value) && value >= 0;
      let { quota_remainder: quota } = await getApi(base + '/recrawl/quota', key, holder, stamp);
      if (!validQuota(quota)) throw fail('api_schema');
      const results = [];
      let stopped = false;
      for (const url of urls) {
        if (stopped || epoch(key) !== stamp || now() > deadline) { results.push({ url, status: 'not_sent' }); continue; }
        if (quota === 0) { results.push({ url, status: 'quota_exceeded' }); continue; }
        try {
          const { status, data } = await apiResponse(base + '/recrawl/queue', key, holder, stamp, {
            method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ url }),
          });
          if (status === 202 && typeof data?.task_id === 'string' && /^[a-f\d-]{36}$/i.test(data.task_id)) {
            results.push({ url, status: 'queued', taskId: data.task_id });
            quota = validQuota(data.quota_remainder) ? data.quota_remainder : quota - 1;
          } else if (status === 409 && data?.error_code === 'URL_ALREADY_ADDED') {
            results.push({ url, status: 'already_queued' });
          } else if (status === 429 && data?.error_code === 'QUOTA_EXCEEDED') {
            quota = 0;
            results.push({ url, status: 'quota_exceeded' });
          } else if (status === 400 && data?.error_code === 'INVALID_URL') {
            results.push({ url, status: 'invalid_url' });
          } else {
            const error = data?.error_code === 'HOST_NOT_VERIFIED' ? 'host_not_verified' : status === 403 ? 'permission_missing' : 'unknown';
            results.push({ url, status: error });
            stopped = true;
          }
        } catch (e) {
          results.push({ url, status: e.code === 'changed_connection' ? 'not_sent' : e.code === 'authorization_revoked' ? 'authorization_required' : 'unknown' });
          stopped = true;
        }
      }
      return { ...publicRecord(holder.record), ...(shared?{connectionId:shared.binding.id}:{}), ...s, results, quotaRemainder: stopped ? null : quota, checkedAt: new Date(now()).toISOString() };
    }));
  }
  const passportScope=input=>{
    const s=scope(input);
    return {...s,...passport.inputs(input,s.target),bindingId:typeof input.bindingId==='string'&&input.bindingId.length<=64?input.bindingId:''};
  };
  function requireDedicatedDirect(source,record){
    if(source==='direct'&&record?.clientId!==DIRECT_OAUTH_CLIENT_ID)throw fail('direct_oauth_client_changed');
  }
  function authorizedRead(source,key,holder,stamp){
    return async(url,{body,headers={},method='GET',tsv=false,direct=false}={})=>{
      requireDedicatedDirect(source,holder.record);
      const send=()=>{
        checked(key,stamp);
        return providerResponse(url,{method,headers:{...(source==='wordstat'?{}:{Authorization:(direct?'Bearer ':'OAuth ')+holder.record.tokens.access}),
          ...(body?{'Content-Type':'application/json'}:{}),...headers},...(body?{body:JSON.stringify(body)}:{}),tsv,preciseIds:direct});
      };
      if(holder.verifyOnly&&!(holder.record.tokens.expiresAt>now()))throw fail('authorization_refresh_required');
      if(!holder.verifyOnly&&source!=='wordstat')holder.record=await refresh(key,holder.record,stamp,false,!holder.transient);
      const revoked=r=>r.status===401||direct&&Number(r.data?.error?.error_code)===53;
      let response=await send();
      if(!holder.verifyOnly&&revoked(response)&&source!=='wordstat'){
        holder.record=await refresh(key,holder.record,stamp,true,!holder.transient);response=await send();
      }
      checked(key,stamp);
      if(revoked(response))throw fail('authorization_revoked');
      if([201,202].includes(response.status)&&tsv)throw passport.error('report_pending',Math.min(900,Math.max(30,response.retryAfter)));
      const providerCode=Number(response.data?.error?.error_code);
      if(response.status===403||direct&&[54,58,3000,3001].includes(providerCode))throw fail(direct?'direct_access_required':'permission_missing');
      if(direct&&providerCode===513)throw fail('advertiser_outside_account');
      if(response.status===429||direct&&[152,506].includes(providerCode))throw passport.error('rate_limit',Math.min(3600,Math.max(60,response.retryAfter)));
      if(response.status!==200||response.data?.error)throw fail('api_unavailable');
      return response.data;
    };
  }
  async function principal(source,read){
    if(source==='direct'){
      const d=await passport.directPrincipal(read);
      return {id:'direct:'+d.id+':'+d.account,login:d.account,role:d.role,representativeRole:d.representativeRole};
    }
    if(source==='webmaster'){
      const user=await read(PROVIDER+'/v4/user');
      if(!Number.isSafeInteger(user.user_id)||user.user_id<=0)throw fail('api_schema');
      return {id:String(user.user_id)};
    }
    // Yandex ID returns the standard id/login fields with a service token.
    // The extra login:info permission is not needed to verify the account.
    const identity=await read('https://login.yandex.ru/info?format=json');
    if(!/^\d{1,20}$/.test(identity.id||'')||typeof identity.login!=='string'||!identity.login||identity.login.length>100)
      throw fail('account_identity_required');
    return {id:String(identity.id),login:identity.login};
  }
  async function passportStatus(input){
    const s=passportScope(input);
    prune();
    const entry=passportOAuth.get(oauthKey(s));
    const oauth=entry?{oauth:{status:entry.status,error:entry.error,checkedAt:entry.checkedAt}}:{};
    if(Object.hasOwn(input,'oauthAttempt')){
      // The waiter needs only the matching result, not a Keychain lookup
      // for every service, and never an external API request.
      if(!managed.has(s.source)||typeof input.oauthAttempt!=='string'||!/^[\w-]{24}$/.test(input.oauthAttempt)||!entry)
        throw fail('invalid_state');
      if(!same(entry.attempt,input.oauthAttempt))throw fail('changed_connection');
      const stamp={source:s.source,projectId:s.projectId,target:s.target,...oauth};
      if(entry.status!=='authorized')return stamp;
      // Only a completed attempt reads public connection metadata. Keep it
      // authorized in the UI even if its following resource search fails.
      const current=()=>passportOAuth.get(oauthKey(s))===entry&&latestCentralOAuth.get(s.source)===entry.attempt;
      if(!current())throw fail('changed_connection');
      const [account,binding]=await Promise.all([connections.account(s.source),connections.binding(s)]);
      if(!current())throw fail('changed_connection');
      const valid=binding?.area.target===s.target&&binding.principal===account?.principal?.id?binding:null;
      return {...stamp,...connections.status(account,valid)};
    }
    if(s.source==='wordstat'){
      const record=await vault.get(serviceKey(s));
      return {source:s.source,status:record?.apiKey?'configured':'disconnected',configured:!!record?.apiKey,
        budgetAvailable:Number.isSafeInteger(record?.remaining)&&record.remaining>0,latestSupportedDate:passport.WORDSTAT_END};
    }
    const legacy=s.source==='webmaster'?await status(input):await (async()=>{
      const [config,record]=await Promise.all([s.source==='direct'?null:vault.get(configKey),vault.get(serviceKey(s))]);
      if(s.source==='direct')return {...publicRecord(record),configured:true,clientId:DIRECT_OAUTH_CLIENT_ID};
      return {...publicRecord(record),configured:!!config,clientId:record?.clientId||config?.clientId||''};
    })();
    const [account,binding]=await Promise.all([connections.account(s.source),connections.binding(s)]);
    const valid=binding?.area.target===s.target?binding:null;
    if(account&&(valid||s.source!=='webmaster'||legacy.status!=='connected')){
      const coverage=input.checkScope===true?{scopeMatches:valid?.principal===account.principal.id&&connections.matchesScope(s.v7&&s.source==='metrika'&&valid?{...s,goal:valid.area.goal}:s,valid)}:{};
      const displaced=s.source==='direct'&&account.clientId!==DIRECT_OAUTH_CLIENT_ID;
      return {...legacy,source:s.source,clientId:s.source==='direct'?DIRECT_OAUTH_CLIENT_ID:account.clientId||legacy.clientId,
        ...connections.status(account,valid),...oauth,...coverage,...(displaced?{status:'reauthorize',authorizationStatus:'reauthorize'}:{})};
    }
    return {source:s.source,...legacy,legacy:true,...oauth,
      ...(s.source!=='webmaster'?{connectionId:'',status:'disconnected',legacyAvailable:legacy.status!=='disconnected'}:{})};
  }
  async function passportConnect(input){
    if(!managed.has(input.source))throw fail('invalid_source');
    return prepare(input,input.source,true);
  }
  async function discoverWebmaster(s,a,read){
    const id=a.principal.id, path=PROVIDER+'/v4/user/'+id+'/hosts';
    const list=await read(path);
    if(!Array.isArray(list?.hosts))throw fail('api_schema');
    const exact=list.hosts.filter(h=>{
      try{return site(h.ascii_host_url)===s.target&&h.verified===true&&typeof h.host_id==='string'&&h.host_id.length<=512&&h.host_id;}catch{return false;}
    });
    const output=[];
    for(const host of exact.slice(0,8)){
      const detail=await read(path+'/'+encodeURIComponent(host.host_id));
      if(detail.verified!==true||detail.host_id!==host.host_id)continue;
      // Do not silently substitute another protocol, domain or port for the
      // confirmed address. A different main mirror must be corrected in GURU.
      if(detail.main_mirror&&detail.main_mirror.host_id!==host.host_id)throw fail('main_mirror_mismatch');
      const proof=await read(path+'/'+encodeURIComponent(host.host_id)+'/verification');
      if(proof.verification_state==='VERIFIED')output.push({id:host.host_id,account:id,site:s.target});
    }
    return output;
  }
  async function passportDiscoverResources(s,a,read){
    if(s.source==='webmaster')return {candidates:await discoverWebmaster(s,a,read),reason:'host_not_found'};
    if(s.source==='metrika'){
      const candidates=await passport.metrikaDiscover(s,read);
      return {candidates,reason:candidates.length?'':'resource_mismatch'};
    }
    const direct=await passport.directDiscover(s,read,a.principal);
    return {candidates:direct.action?[]:[direct.resource],reason:direct.action,representativeRole:direct.mine.representativeRole};
  }
  async function passportVerifyAccess(s,expectedBinding){
    const legacyKey=serviceKey(s);
    const [account,binding,legacy]=await Promise.all([
      connections.account(s.source),connections.binding(s),vault.get(legacyKey),
    ]);
    const match=b=>b?.area.target===s.target?b.id:'';
    const bindingId=match(binding);
    if(expectedBinding!==undefined&&expectedBinding!==bindingId)throw fail('changed_connection');
    const useLegacy=!account||s.source==='webmaster'&&binding?.area.target!==s.target&&legacy?.state==='connected';
    const key=useLegacy?legacyKey:account.key;
    return locked(key,async()=>{
      const [current,currentBinding]=await Promise.all([connections.account(s.source),connections.binding(s)]);
      if(current?.connectionId!==account?.connectionId||match(currentBinding)!==bindingId)throw fail('changed_connection');
      const record=useLegacy?await vault.get(key):current?.record;
      if(useLegacy&&record?.connectionId!==legacy?.connectionId)throw fail('changed_connection');
      if(!record?.tokens)throw fail(record?'authorization_revoked':'authorization_required');
      const read=authorizedRead(s.source,key,{record,verifyOnly:true},epoch(key));
      const actor=useLegacy?{principal:await principal(s.source,read)}:current;
      const domain=s.source==='direct'&&currentBinding?.area.projectMode;
      if(domain&&!connections.matchesScope(s,currentBinding))throw fail('binding_mismatch');
      const verifiedScope=domain?{...s,account:currentBinding.area.account,campaignIds:currentBinding.area.campaignIds}:s;
      const {candidates,reason,representativeRole}=await passportDiscoverResources(verifiedScope,actor,read);
      const [latestAccount,latestBinding]=await Promise.all([connections.account(s.source),connections.binding(s)]);
      if(latestAccount?.connectionId!==account?.connectionId||match(latestBinding)!==bindingId)throw fail('changed_connection');
      const resource=candidates.length===1?candidates[0]:null;
      // No binding proof, adoption, or write of access status to the vault.
      return {source:s.source,projectId:s.projectId,target:s.target,
        account:{...connections.status({...actor,record},null).account,...(representativeRole?{representativeRole}:{})},
        accountVersion:record.connectionId||'',bindingId,
        verification:{status:resource?'available':candidates.length>1?'ambiguous':'unavailable',
          checkedAt:new Date(now()).toISOString(),resource,reason:resource?'':candidates.length>1?'binding_ambiguous':reason}};
    });
  }
  async function passportReuseWebmaster(s){
    const legacyKey=serviceKey(s);
    return locked(legacyKey,async()=>{
      const [legacy,existing,current]=await Promise.all([vault.get(legacyKey),connections.account(s.source),connections.binding(s)]);
      if(current){
        if(current.area.target!==s.target||current.access!=='available'||!legacy?.tokens||!existing?.record?.tokens||
          current.principal!==existing.principal.id||String(legacy.userId)!==current.principal||legacy.hostId!==current.resource.id||
          existing.credentialKey!==legacyKey||existing.connectionId!==legacy.connectionId)
          throw fail('binding_mismatch');
        return {source:s.source,projectId:s.projectId,target:s.target,...connections.status(existing,current),reused:true};
      }
      if(legacy?.state!=='connected'||!legacy.tokens||legacy.target!==s.target||!legacy.verifiedAt||!legacy.hostId||!legacy.userId)
        throw fail('host_not_verified');
      if(existing&&(existing.credentialKey!==legacyKey||existing.connectionId!==legacy.connectionId||
        existing.principal.id!==String(legacy.userId)))throw fail('account_mismatch');
      const read=authorizedRead(s.source,legacyKey,{record:legacy,verifyOnly:true},epoch(legacyKey));
      const actor={principal:await principal(s.source,read)};
      if(actor.principal.id!==String(legacy.userId))throw fail('account_mismatch');
      const candidates=await discoverWebmaster(s,actor,read);
      if(candidates.length!==1||candidates[0].id!==legacy.hostId)throw fail('host_not_verified');
      const account=existing||await connections.adopt(s,legacy,legacyKey,actor.principal);
      if(account?.credentialKey!==legacyKey||account?.connectionId!==legacy.connectionId)throw fail('changed_connection');
      const found=await connections.issue(s,account,candidates,'',null);
      if(found.options?.length!==1)throw fail('binding_ambiguous');
      return {...await connections.bind(s,found.options[0].token),reused:true};
    });
  }
  async function passportDiscover(input){
    const s=passportScope(input);
    if(!managed.has(s.source))throw fail('invalid_source');
    if(input.verifyOnly===true){
      const expected=typeof input.bindingId==='string'?s.bindingId:undefined;
      return oneRequest(prefix+'verify-access:'+passport.hash([s,expected??null]),()=>passportVerifyAccess(s,expected));
    }
    if(input.reuseLegacy===true){
      if(s.source!=='webmaster')throw fail('invalid_source');
      return oneRequest(prefix+'reuse-webmaster:'+passport.hash(s),()=>passportReuseWebmaster(s));
    }
    return oneRequest(prefix+'discovery:'+passport.hash(s),async()=>{
      let account=await connections.account(s.source);
      if(!account){
        const legacyKey=serviceKey(s);
        account=await locked(legacyKey,async()=>{
          const existing=await connections.account(s.source);
          if(existing)return existing;
          const record=await vault.get(legacyKey);
          if(!record?.tokens)return null;
          const p=await principal(s.source,authorizedRead(s.source,legacyKey,{record},epoch(legacyKey)));
          return connections.adopt(s,record,legacyKey,p);
        });
      }
      if(!account?.record?.tokens)throw fail(account?'authorization_revoked':'authorization_required');
      const current=await connections.binding(s);
      // Discovery does no statistics calls.
      const result=await locked(account.key,async()=>{
        const a=await connections.account(s.source);
        if(!a?.record?.tokens||a.connectionId!==account.connectionId)throw fail('changed_connection');
        const read=authorizedRead(s.source,a.key,{record:a.record},epoch(a.key));
        return passportDiscoverResources(s,a,read);
      });
      return connections.issue(s,account,result.candidates,result.candidates.length?'':result.reason,current);
    });
  }
  async function passportBind(input){
    const s=passportScope(input);
    if(!managed.has(s.source)||typeof input.proof!=='string'||!/^[\w-]{43}$/.test(input.proof))throw fail('binding_proof_invalid');
    const a=await connections.account(s.source);
    if(!a?.record?.tokens)throw fail('authorization_required');
    return locked(a.key,async()=>{
      const live=await connections.account(s.source);
      if(live?.key!==a.key||live.connectionId!==a.connectionId)throw fail('changed_connection');
      requireDedicatedDirect(s.source,live.record);
      return connections.bind(s,input.proof);
    });
  }
  async function passportFetch(input) {
    let s=passportScope(input),key=serviceKey(s), approved=null;
    const verifyOnly=input.verifyOnly===true&&s.catalogV2===true;
    if(s.source==='wordstat'&&input.manual!==true)throw fail('budget_required');
    const proofScope=async()=>{
      if(s.source!=='metrika'||!s.v7)return s;
      const binding=await connections.binding(s);
      // A selected goal is an optional read filter, not an OAuth/resource change.
      return binding?{...s,goal:binding.area.goal}:s;
    };
    if(managed.has(s.source)){
      approved=await connections.verify(await proofScope());
      // The former Webmaster link already binds project, exact host and
      // verified account server-side. Leave its existing read path intact.
      if(!approved&&(s.source!=='webmaster'||verifyOnly))throw fail('binding_required');
      if(approved)key=approved.a.key;
    }
    const fingerprint=passport.hash([s,verifyOnly,s.source==='direct'&&s.v7?'dated-ad-delivery-v1':null,s.source==='webmaster'&&s.catalogV2?input.urlExport||null:null,input.historical||null,input.phrase||'',input.region||'',input.from||'',input.to||'']);
    return oneRequest(key+':passport:'+fingerprint,()=>locked(key,async()=>{
      if(approved){
        const live=await connections.verify(await proofScope());
        if(!live||live.a.key!==key||live.a.connectionId!==approved.a.connectionId||live.b.id!==approved.b.id)
          throw fail('changed_connection');
        approved=live;
        if(s.source==='metrika')s={...s,counter:live.b.area.counter};
        if(s.source==='direct')s={...s,principal:live.a.principal,confirmedResource:live.b.resource,
          ...(live.b.area.projectMode?{account:live.b.area.account,campaignIds:live.b.area.campaignIds}:{})};
      }
      const record=approved?.a.record||await vault.get(key),stamp=epoch(key),time=now();
      if(s.source!=='wordstat'&&!record?.tokens)throw fail(record?.state==='reauthorize'?'authorization_revoked':'authorization_required');
      requireDedicatedDirect(s.source,record);
      const connection=approved?.b.id||record?.connectionId||'';
      const stateKey=key+':'+connection+':'+fingerprint+':'+(approved?.a.connectionId||'');
      const latest=passportCache.get(stateKey);
      if(latest&&time-latest.at<(s.assessmentOnly?240000:86400000)&&input.manual!==true)return latest.packet;
      const directAssessment=s.source==='direct'&&s.v7&&s.assessmentOnly;
      const stream=directAssessment?s.evaluation&&!s.batch?.length?'campaigns':!s.evaluation?'landings':'combined':
        s.assessmentOnly?'assessment':'regular';
      const attemptKey=passport.hash([s.source,s.projectId,s.target,connection,stream]);
      const sharedLimit=s.source==='direct'&&s.v7?passport.hash([s.source,s.projectId,s.target,connection,'direct-provider-limit']):'';
      const next=Math.max(passportAttempts.get(attemptKey)?.next||0,passportAttempts.get(sharedLimit)?.next||0);
      if(next>time)throw passport.error('rate_limit',Math.ceil((next-time)/1000));
      const defer=(code,seconds)=>{
        const value={next:(sharedLimit?now():time)+seconds*1000};
        passportAttempts.set(attemptKey,value);
        if(sharedLimit&&code==='rate_limit')passportAttempts.set(sharedLimit,value);
      };
      if(s.source!=='wordstat'&&!verifyOnly)passportAttempts.set(attemptKey,{next:time+(s.assessmentOnly?2500:60000)});
      for(const map of [passportAttempts,passportCache,archiveAttempts,archiveReceipts])while(map.size>48)map.delete(map.keys().next().value);
      const holder={record,verifyOnly}, read=authorizedRead(s.source,key,holder,stamp);
      try {
        let base,wmResource;
        const webmasterRead=async (anchor,range,prefix=false)=>{
          if(!base)base=approved?'/v4/user/'+approved.a.principal.id+'/hosts/'+encodeURIComponent(approved.b.resource.id):
            connectionCurrent(record,s.target)?'/v4/user/'+record.userId+'/hosts/'+encodeURIComponent(record.hostId):await identify(key,holder,stamp,s.target);
          wmResource ||= approved?.b.resource||{ id:holder.record.hostId,account:String(holder.record.userId),site:s.target };
          const zone='Europe/Moscow';
          const plan=passport.measurementPeriods(time,zone,s.start);
          const period=range||(!anchor&&plan?.current)||passport.window30(time,zone,anchor);
          const params=[
            ['date_from',period.start],['date_to',period.end],['device_type_indicator','ALL'],
            ...['TOTAL_SHOWS','TOTAL_CLICKS','AVG_SHOW_POSITION'].map(value=>['query_indicator',value]),
          ];
          let raw;
          try { if(!s.assessmentOnly||range) {
            const path=base+'/search-queries/all/history?'+new URLSearchParams(params);
            raw=verifyOnly?await read(PROVIDER+path):await getApi(path,key,holder,stamp);
          }}
          catch(e){if(e.code!=='no_statistics')throw e;}
          const prefixEnd=prefix&&raw?passport.webmasterPrefix(raw,period):'';
          const slice=raw&&(!prefix||prefixEnd)?passport.webmasterHistory(raw,prefix?{...period,end:prefixEnd}:period,wmResource,time):null;
          if(slice && !anchor && !range && !verifyOnly){
            const optional=await Promise.allSettled([
              getApi(base+'/search-queries/popular?'+new URLSearchParams([...params,['order_by','TOTAL_SHOWS'],['limit','50']]),key,holder,stamp),
              getApi(base+'/summary',key,holder,stamp),
            ]);
            if(optional.some(row=>['authorization_revoked','changed_connection'].includes(row.reason?.code)))throw optional.find(row=>row.reason?.code==='authorization_revoked'||row.reason?.code==='changed_connection').reason;
            const [popular,summary]=optional.map(row=>row.value);
            if(Array.isArray(popular?.queries)){
              slice.details.queries=popular.queries.slice(0,50).flatMap(row=>
                typeof row.query_text==='string'&&row.query_text.length<=512&&typeof row.query_id==='string'&&row.query_id.length<=128
                ?[{id:row.query_id,text:row.query_text}]:[]);
            }
            if(Number.isSafeInteger(summary?.searchable_pages_count)&&summary.searchable_pages_count>=0)
              slice.details.indexed=summary.searchable_pages_count;
            slice.revision=passport.hash({...slice,revision:undefined,receivedAt:undefined});
          }
          const datasets=slice?[slice]:[], comparisons=[],historical=[],assessment=[],monitoring=[],assessmentErrors=Object.create(null);
          let action;
          if(s.catalogV2 && !range){
            const jobs=s.products.filter(job=>s.batch.includes(job.productId));
            const candidate=(scope,config,role,rows)=>assessment.push(...rows.map(row=>({scope,config,role,row})));
            if(!anchor&&s.evaluation){
              const ranges=passport.evaluationRanges(s.evaluation,time,zone);
              if(ranges){
                const result=await Promise.allSettled([webmasterRead(null,ranges.current,true),
                  ...(s.skipBaseline?[]:[webmasterRead(null,ranges.before)])]);
                for(const [index,item] of result.entries()){
                  if(item.status==='fulfilled')candidate('',s.evaluation,index?'baseline':'after',item.value.datasets);
                  else if(['authorization_revoked','changed_connection'].includes(item.reason?.code))throw item.reason;
                  else {action='partial_statistics';assessmentErrors['']=item.reason?.code||'api_unavailable';}
                }
                const last=result[0].value?.datasets[0]?.period.end;
                const subset=last&&passport.evaluationPair(ranges.before,ranges.current,last);
                if(subset&&subset.before.start!==ranges.before.start){
                  try {candidate('',s.evaluation,'before',(await webmasterRead(null,subset.before)).datasets);}
                  catch(e){if(['authorization_revoked','changed_connection'].includes(e.code))throw e;action='partial_statistics';assessmentErrors['']=e.code||'api_unavailable';}
                }
              }
            }
            if(!anchor&&plan&&!s.assessmentOnly){
              const results=await Promise.allSettled([webmasterRead(null,plan.comparison),
                ...(plan.days<30&&s.history?[webmasterRead(null,plan.before)]:[])]);
              for(const [index,entry]of results.entries()){
                if(entry.status==='fulfilled')(index?historical:comparisons).push(...entry.value.datasets);
                else if(['authorization_revoked','changed_connection'].includes(entry.reason?.code))throw entry.reason;
                else action='partial_statistics';
              }
            }
            if(jobs.length){
              const periods=job=>anchor||passport.measurementPeriods(time,zone,job.start)?.current||passport.window30(time,zone);
              const groups=new Map();
              for(const job of jobs){
                const path=new URL(job.url).pathname;
                if(!groups.has(path))groups.set(path,[]);
                groups.get(path).push(job);
              }
              const requests=[...groups];
              for(let offset=0;offset<requests.length;offset+=3)await Promise.all(requests.slice(offset,offset+3).map(async([path,selected])=>{
                try{
                  const reply=await read(PROVIDER+base+'/query-analytics/list',{method:'POST',
                    body:{text_indicator:'URL',limit:100,device_type_indicator:'ALL',search_location:'WEB_LOCATION',
                      filters:{text_filters:[{text_indicator:'URL',operation:'TEXT_CONTAINS',value:path}]}}});
                  const slices=passport.webmasterPages(reply,selected,periods,wmResource,time);
                  (s.assessmentOnly?monitoring:datasets).push(...slices);
                  if(!anchor)comparisons.push(...passport.webmasterPages(reply,selected.filter(job=>passport.measurementPeriods(time,zone,job.start)),
                    job=>passport.measurementPeriods(time,zone,job.start).comparison,wmResource,time));
                  if(!anchor)for(const job of selected){
                    const ranges=passport.evaluationRanges(job.evaluation,time,zone);
                    if(!ranges)continue;
                    const rows=passport.webmasterPages(reply,[job],()=>ranges.current,wmResource,time,true);
                    const last=rows[0]?.period.end;
                    if(!last)continue;
                    candidate(job.productId,job.evaluation,'after',rows);
                    const pair=passport.evaluationPair(ranges.before,ranges.current,last);
                    candidate(job.productId,job.evaluation,'before',passport.webmasterPages(reply,[job],()=>pair.before,wmResource,time));
                    if(pair.before.start!==ranges.before.start)
                      candidate(job.productId,job.evaluation,'baseline',passport.webmasterPages(reply,[job],()=>ranges.before,wmResource,time));
                  }
                  if(slices.length<selected.length||slices.some(row=>!row.complete))action||='partial_statistics';
                }catch(e){if(['authorization_revoked','changed_connection'].includes(e.code))throw e;action='product_slice_unavailable';for(const job of selected)assessmentErrors[job.productId]=e.code||'api_unavailable';}
              }));
            }
          }
          return {resource:wmResource,datasets,comparisons,historical,...(monitoring.length?{monitoring}:{}),...(Object.keys(assessmentErrors).length?{assessmentErrors}:{}),...(assessment.length?{assessment}:{}),...(action?{action}:{})};
        };
        const webmasterArchive=async result=>{
          if(verifyOnly)return;
          const jobs=s.products.filter(job=>s.batch.includes(job.productId));
          const archive=input.urlExport;
          const root=PROVIDER+base+'/pro/serp/';
          if(!base)return;
          const receiptKey=passport.hash([s.projectId,s.target,connection]);
          const retained=archiveReceipts.get(receiptKey);
          let pending=retained?{id:retained.id,scope:retained.scope,url:retained.url,dates:retained.dates,started:retained.started}:archive?.pending;
          const state=(scope,code,seconds=0)=>{
            if(scope)(result.assessmentErrors||=Object.create(null))[scope]=code;
            result.action=code;
            if(seconds)result.retryAfter=seconds;
          };
          const nextQuota=()=>Math.max(60,Math.ceil((Date.parse(passport.window30(time,'Europe/Moscow').end)+2*86400000-10800000+300000-time)/1000));
          const close=id=>{if(archiveReceipts.get(receiptKey)?.id===id)archiveReceipts.delete(receiptKey);};
          const active=jobs.find(job=>job.productId===pending?.scope&&job.url===pending.url);
          const retired=archive?.pending?.id===pending?.id&&archive?.retired===true;
          // One outstanding export per project/resource. Reading another scope's
          // site/URL statistics is independent and never starts a duplicate export.
          if(!jobs.length&&!pending)return;
          const open=pending&&typeof pending.id==='string'&&/^[a-zA-Z0-9_-]{1,128}$/.test(pending.id)&&
            Array.isArray(pending.dates)&&pending.dates.length<=30&&pending.dates.length&&
            pending.dates.every(date=>passport.exportDays({start:date,end:date}).length===1);
          if(open){
            const started=Number.isSafeInteger(pending.started)&&pending.started<=time&&pending.started>0?pending.started:time;
            pending={...pending,started};
            if(time-started>=26*3600000){
              close(pending.id);result.urlExport={closedId:pending.id};
              state(pending.scope,'url_export_timeout');return;
            }
            const delay=retained?.id===pending.id?retained.nextCheckAt||0:0;
            if(delay>time){
              result.urlExport={pending};state(pending.scope,'url_export_pending',Math.ceil((delay-time)/1000));return;
            }
            const status=await read(root+'queries/download/'+encodeURIComponent(pending.id));
            if(status.download_status==='IN_PROGRESS'){
              archiveReceipts.set(receiptKey,{...pending,nextCheckAt:time+900000});
              result.urlExport={pending};state(pending.scope,'url_export_pending',900);return;
            }
            if(status.download_status==='SUCCESS'&&!active&&!retired){
              result.urlExport={pending};state(pending.scope,'url_export_pending',900);return;
            }
            if(!active||status.download_status!=='SUCCESS'){
              close(pending.id);
              result.urlExport={closedId:pending.id};
              if(active)state(pending.scope,'url_export_unavailable',3600);
              return;
            }
            const plan=passport.measurementPeriods(time,'Europe/Moscow',active.start);
            const evaluation=passport.evaluationRanges(active.evaluation,time,'Europe/Moscow');
            const current=evaluation?.current||plan?.current||passport.window30(time,'Europe/Moscow');
            let link;
            try{link=new URL(status.url);}catch{throw fail('api_schema');}
            if(link.origin!=='https://storage.mds.yandex.net'||link.username||link.password||link.hash||
              link.pathname!=='/get-webmaster-download/'+encodeURIComponent(pending.id))throw fail('api_schema');
            const download=await providerResponse(link.href,{tsv:true});
            if(download.status!==200)throw fail('url_export_unavailable');
            result.urlExport={rows:passport.parseWebmasterExport(download.data,active,new Set(pending.dates)),
              scope:active.productId,url:active.url,checkedDates:pending.dates,windows:{current,
                ...(evaluation?{historical:evaluation.before}:plan?{historical:plan.before,comparison:plan.comparison}:{})},
              receivedAt:new Date(time).toISOString()};
            close(pending.id);
            return;
          }
          const needs=[];
          for(const job of jobs){
            const plan=passport.measurementPeriods(time,'Europe/Moscow',job.start);
            const evaluation=passport.evaluationRanges(job.evaluation,time,'Europe/Moscow');
            const period=plan?.current||passport.window30(time,'Europe/Moscow');
            const index=Array.isArray(archive?.checked)&&archive.checked.find(row=>row.scope===job.productId&&row.url===job.url);
            const known=new Set(Array.isArray(index?.dates)?index.dates.slice(0,1100):[]);
            const days=range=>{
              if(!range)return [];
              const first=Date.parse(range.start),last=Date.parse(range.end),n=1+(last-first)/86400000;
              return n>0&&n<=550?Array.from({length:n},(_,idx)=>new Date(first+idx*86400000).toISOString().slice(0,10)):[];
            };
            const want=[...new Set(evaluation?[...days(evaluation.before),...days(evaluation.current)]:
              [...passport.exportDays(period),...(plan?passport.exportDays(plan.before):[])])].filter(date=>!known.has(date)).sort();
            if(want.length)needs.push([job,want]);
            else if(job.evaluation)state(job.productId,'url_export_checked');
          }
          if(!needs.length||verifyOnly)return;
          const attempt=archiveAttempts.get(receiptKey);
          const firstScope=needs[0][0].productId;
          const receiptUnknown=archive?.submission;
          const savedReason=reason=>['url_export_http_504','url_export_submit_unconfirmed'].includes(reason);
          const stored=savedReason(receiptUnknown?.reason)&&Number.isSafeInteger(receiptUnknown.at)&&
            receiptUnknown.at>0&&receiptUnknown.at<=time?{at:receiptUnknown.at,reason:receiptUnknown.reason,
              ...(Number.isSafeInteger(receiptUnknown.retryAt)&&receiptUnknown.retryAt>receiptUnknown.at?{retryAt:receiptUnknown.retryAt}:{})}:null;
          const saved=attempt?.unknown&&(!stored||(attempt.unknown.retryAt||attempt.unknown.at)>=(stored.retryAt||stored.at))
            ?attempt.unknown:stored;
          if(saved&&(input.manual!==true||Math.max(saved.at+3600000,saved.retryAt||0)>time)){
            result.urlExport={submission:saved};state(firstScope,saved.reason);return;
          }
          if(attempt?.next>time){
            if(saved){result.urlExport={submission:saved};state(firstScope,saved.reason);}
            else state(firstScope,attempt.reason||'url_export_unavailable',Math.ceil((attempt.next-time)/1000));
            return;
          }
          const [available,limits]=await Promise.all([read(root+'dates'),read(PROVIDER+base+'/pro/limits')]);
          if(!Array.isArray(available.dates)||!Array.isArray(limits.limits))throw fail('api_schema');
          const free=limits.limits.filter(row=>row.feature==='PRO_SERP'&&row.is_active===true&&row.tariff_id===null&&
            Number.isSafeInteger(row.remaining)&&row.remaining>=0);
          if(free.length!==1){state(firstScope,'url_export_unavailable',3600);return;}
          if(!free[0].remaining){state(firstScope,'url_export_quota',nextQuota());return;}
          const present=new Set(available.dates);
          const latest=[...present].filter(day=>passport.exportDays({start:day,end:day}).length===1).sort().at(-1);
          const row=needs.map(([job,want])=>{
            const usable=want.filter(date=>present.has(date));
            if(!usable.length)state(job.productId,latest&&want.some(date=>date>latest)?'url_export_wait_dates':'url_export_dates_unavailable',
              latest&&want.some(date=>date>latest)?nextQuota():0);
            return [job,usable];
          }).find(([,want])=>want.length);
          if(!row)return;
          const [job,want]=row, dates=want.slice(0,Math.min(30,free[0].remaining));
          const url=new URL(job.url);
          if((url.pathname+url.search).startsWith('//'))throw fail('api_schema');
          // Avoid immediately repeating a POST whose response may have been lost.
          const unknown=(reason)=>{
            const submission={at:now(),reason};
            archiveAttempts.set(receiptKey,{next:submission.at+3600000,unknown:submission});
            result.urlExport={submission};state(job.productId,reason);
          };
          archiveAttempts.set(receiptKey,{next:time+3600000});
          let response;
          try{
            response=await apiResponse(base+'/pro/serp/queries/download/',key,holder,stamp,
              {method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({
                paths:[url.pathname+url.search],dates,region_ids:[],use_pro_tariff:'false',
              })});
          }catch(e){
            if(!['network_unavailable','invalid_response','response_too_large'].includes(e.code))throw e;
            unknown('url_export_submit_unconfirmed');return;
          }
          const rejected=(code,seconds)=>{
            const next=now()+(seconds||0)*1000;
            const submission=saved&&seconds?{...saved,retryAt:next}:saved;
            archiveAttempts.set(receiptKey,{next,reason:code,unknown:submission});
            if(submission){result.urlExport={submission};state(job.productId,submission.reason);}
            else state(job.productId,code,seconds);
          };
          if(response.status===403&&response.data?.code==='LIMITS_EXCEEDED'){
            rejected('url_export_quota',nextQuota());return;
          }
          if(response.status===429){
            rejected('url_export_quota',Number.isSafeInteger(response.retryAfter)&&response.retryAfter>0&&
              Number.isSafeInteger(now()+response.retryAfter*1000)?Math.max(60,response.retryAfter):3600);return;
          }
          if(response.status>=500){unknown(response.status===504?'url_export_http_504':'url_export_submit_unconfirmed');return;}
          if(response.status===400&&response.data?.code==='SOME_DATES_ARE_UNAVAILABLE'){
            rejected('url_export_wait_dates',nextQuota());return;
          }
          const {task_id:id,pro_quota_used:paid}=response.data||{};
          if(![200,202].includes(response.status)){
            rejected('url_export_request_rejected');return;
          }
          if(typeof id!=='string'||!/^[a-zA-Z0-9_-]{1,128}$/.test(id)||paid!==0){
            unknown('url_export_submit_unconfirmed');return;
          }
          result.urlExport={pending:{id,scope:job.productId,url:job.url,dates,started:time}};
          archiveReceipts.set(receiptKey,{...result.urlExport.pending,nextCheckAt:time+900000});
          state(job.productId,'url_export_pending',900);
        };
        const legacyDirectProjection=s.source==='direct'&&s.v7&&!s.assessmentOnly&&!verifyOnly&&!approved?.b.area.projectMode;
        const fetchData=async anchor=>s.source==='webmaster' ? webmasterRead(anchor) :
          s.source==='metrika' ? passport.metrika({...s,anchor},read,time) :
          s.source==='direct' ? passport.direct({...s,anchor,...(legacyDirectProjection?{v7:false}:{})},read,time) :
          passport.wordstat(input,record,read,time,async()=>{
            checked(key,stamp);await vault.set(key,{...record,remaining:record.remaining-1});
          });
        const result=await fetchData(null);
        if(legacyDirectProjection)result.legacyProjection=true;
        if(s.source==='webmaster'&&s.catalogV2){
          try { await webmasterArchive(result); }
          catch(e){
            if(['authorization_revoked','changed_connection'].includes(e.code))throw e;
            result.action=e.code==='rate_limit'?'url_export_quota':'url_export_unavailable';
            result.retryAfter=e.retryAfter||3600;
            // Keep a pending task on transient failures; discard failed/invalid files.
            if(input.urlExport?.pending&&['rate_limit','network_unavailable','api_unavailable'].includes(e.code))
              result.urlExport={pending:input.urlExport.pending};
            for(const job of s.products.filter(job=>s.batch.includes(job.productId)))
              (result.assessmentErrors||=Object.create(null))[job.productId]=result.action;
          }
        }
        // Historical series are separate and optional. A failure never
        // discards the current data or advances the shared anchor.
        if(input.historical && ['metrika','webmaster'].includes(s.source) &&
          result.datasets.some(row=>row.period.start!==input.historical.start||row.period.end!==input.historical.end)){
          try {
            const historical=await fetchData(input.historical);
            if(historical.resource.id===result.resource.id&&historical.resource.account===result.resource.account)result.historical=[...(result.historical||[]),...historical.datasets];
          } catch(e){if(['authorization_revoked','changed_connection'].includes(e.code))throw e;}
        }
        checked(key,stamp);
        if(approved){
          const live=await connections.account(s.source), current=await connections.binding(s);
          if(live?.connectionId!==approved.a.connectionId||!live.record?.tokens||current?.id!==approved.b.id)throw fail('changed_connection');
          if(!verifyOnly){
            if(['campaign_access_missing','advertiser_not_delegated','advertiser_outside_account'].includes(result.action))await connections.noteAccess(s,approved.b,'forbidden');
            else await connections.noteAccess(s,approved.b,'available');
          }
          const endAccount=await connections.account(s.source), endBinding=await connections.binding(s);
          if(endAccount?.connectionId!==approved.a.connectionId||!endAccount.record?.tokens||endBinding?.id!==approved.b.id)
            throw fail('changed_connection');
        }
        const packet={ ...result, source:s.source, projectId:s.projectId, target:s.target, connectionId:connection };
        if(!verifyOnly&&result.retryAfter&&!String(result.action||'').startsWith('url_export_'))defer(result.action,result.retryAfter);
        // A valid campaign baseline can arrive while another Direct window
        // is incomplete or still settling. Do not cache it as a complete read.
        const incompleteDirect=s.source==='direct'&&s.v7&&Object.keys(result.assessmentErrors||{}).length>0;
        if(s.source!=='wordstat' && !result.action&&!incompleteDirect)passportCache.set(stateKey,{packet,at:time});
        return packet;
      } catch(e) {
        if(!verifyOnly&&approved&&['authorization_revoked','permission_missing','direct_access_required','resource_mismatch','host_not_verified','advertiser_outside_account'].includes(e.code))
          await connections.noteAccess(s,approved.b,'forbidden');
        if(!verifyOnly&&e.retryAfter)defer(e.code,e.retryAfter);
        if(!verifyOnly && e.code==='authorization_revoked' && record?.tokens && epoch(key)===stamp)
          await vault.set(key,{...holder.record,tokens:null,state:'reauthorize'});
        throw e;
      }
    }));
  }
  async function disconnect(input) {
    const s=scope(input),key=keyFor(s);
    if(await legacyCredentialShared('webmaster',key) || await webmasterContext(s))throw fail('shared_read_only');
    epochs.set(key,epoch(key)+1);
    for(const [id,t]of states)if(t.key===key)states.delete(id);
    for(const [id,t]of tickets)if(!t.central&&keyFor(t)===key)tickets.delete(id);
    return locked(key,async()=>{
      if(await legacyCredentialShared('webmaster',key)||await webmasterContext(s))throw fail('shared_read_only');
      await vault.remove(key);
      return {status:'disconnected'};
    });
  }
  return { status, check, configure, prepare, begin, callback, oauthCookieName, data, recrawl, disconnect, passportLaunchReady, passportStatus, passportConnect, passportFetch, passportDiscover, passportBind, setDirectClientSecret };
}
const messages = {
  invalid_state:'Авторизация устарела или открыта в другом браузере. Начните подключение из GURU заново.',
  authorization_expired:'Попытка входа истекла. Вернитесь в Паспорт и получите новую ссылку.',
  invalid_scope:'Яндекс отклонил запрошенные разрешения OAuth. Проверьте доступы существующего приложения.',
  invalid_code:'Яндекс не вернул действительный код авторизации. Начните новый вход из Паспорта.',
  oauth_callback_failed:'Яндекс вернул ошибку при завершении авторизации. Повторите вход с новой ссылкой.',
  oauth_exchange_failed:'Не удалось обменять код авторизации. Начните новый вход из Паспорта.',
  oauth_invalid_tokens:'Яндекс не вернул пригодное разрешение. Проверьте OAuth-приложение и начните новый вход.',
  authorization_denied:'Доступ не предоставлен. Настройки проекта не изменены.',
  shared_read_only:'Разрешение используется другими проектами. Для повторного входа откройте Паспорт проекта.',
  direct_access_required:'API Директа не подтвердил доступ. Проверьте одобрение заявки OAuth-приложения и роль аккаунта, затем повторите вход.',
  direct_cabinet_empty:'В авторизованном рекламном кабинете нет доступных кампаний.',
  direct_project_campaigns_not_found:'API не вернул объявления с подтверждённым URL сайта проекта. Рекламный кабинет не привязан.',
  direct_history_unconfirmed:'Директ не подтвердил, что URL объявления не менялся в проверяемый период.',
  direct_scope_unconfirmed:'Объявления для этой посадочной страницы не подтверждены.',
  advertiser_outside_account:'API Директа не подтвердил кабинет или роль аккаунта. Проверьте доступ на чтение Директа.',
  account_mismatch:'Выбран другой аккаунт. Войдите в ранее подтверждённый аккаунт Яндекса.',
  account_identity_required:'Яндекс не подтвердил идентификатор или логин аккаунта. Повторите вход под нужным аккаунтом.',
  permission_missing:'Яндекс отклонил запрошенные права. Проверьте разрешения указанного сервиса в OAuth-приложении.',
  host_not_found:'Сайт не найден в списке сайтов этого аккаунта Яндекса.', host_not_verified:'Права на сайт не подтверждены в Яндекс Вебмастере.',
  authorization_refresh_required:'Срок сохранённого разрешения истёк. Авторизуйте аккаунт заново в Паспорте проекта.',
  authorization_revoked:'Разрешение отозвано или истекло. Подключите Яндекс Вебмастер заново.', authorization_required:'Требуется авторизация Яндекса.',
  vault_locked_or_unavailable:'Связка ключей macOS недоступна или заблокирована.', vault_unavailable:'Для защищённого хранения требуется Связка ключей macOS.',
  direct_oauth_client_changed:'Директ настроен на отдельное OAuth-приложение. Авторизуйте Директ заново в Паспорте проекта.',
  direct_oauth_secret_required:'Для обновления токена Директа сохраните Client Secret в Связку ключей через локальный скрипт настройки GURU.',
  invalid_client:'Яндекс не принял OAuth-приложение. Проверьте Client ID и тип приложения.', network_unavailable:'Не удалось связаться с Яндексом. Повторите позже.',
  application_already_configured:'OAuth-приложение уже настроено. Смена приложения требует отдельного перенастроенного подключения.',
  invalid_recrawl_urls:'В списке есть некорректные адреса или адреса другого сайта. Повторите проверку страниц.',
  changed_connection:'Подключение изменилось. Проверьте страницы заново перед отправкой.',
};
function createHandler(service) {
return async function handler(req,res) {
  const headers = { 'Cache-Control':'no-store', 'Referrer-Policy':'no-referrer', 'X-Content-Type-Options':'nosniff' };
  for (const [k,v] of Object.entries(headers)) res.setHeader(k,v);
  const send = (status,value) => { res.statusCode=status;res.setHeader('Content-Type','application/json; charset=utf-8');res.end(JSON.stringify(value)); };
  const html = (text,code='',passportFlow=false) => {
    const title=passportFlow?'Авторизация Яндекса':'Яндекс Вебмастер';
    const next=passportFlow?'Вернитесь в исходную вкладку GURU. Эту вкладку можно закрыть.':
      'Вернитесь в GURU и нажмите «Обновить данные». Эту вкладку можно закрыть.';
    res.statusCode=200;res.setHeader('Content-Type','text/html; charset=utf-8');res.setHeader('Content-Security-Policy',"default-src 'none'; style-src 'unsafe-inline'; frame-ancestors 'none'");
    return res.end('<!doctype html><meta charset="utf-8"><title>GURU · '+title+'</title><main data-guru-oauth-error="'+code+'" style="font:18px system-ui;max-width:650px;margin:60px auto;padding:24px"><h1>'+title+'</h1><p>'+text+'</p><p>'+next+'</p></main>');
  };
  const passportLaunchPage=(status,text)=>{
    res.statusCode=status;
    res.setHeader('Content-Type','text/html; charset=utf-8');
    res.setHeader('Content-Security-Policy',"default-src 'none'; style-src 'unsafe-inline'; frame-ancestors 'none'; form-action 'self' https://oauth.yandex.ru https://passport.yandex.ru https://id.yandex.ru");
    // Keep Origin on the same-origin form POST, but don't send the ticket
    // as a referrer to Yandex. The 303 response uses no-referrer above.
    if(status===200)res.setHeader('Referrer-Policy','same-origin');
    return res.end('<!doctype html><meta charset="utf-8"><title>GURU · Авторизация Яндекса</title><main style="font:18px system-ui;max-width:650px;margin:60px auto;padding:24px"><h1>Авторизация Яндекса</h1><p>'+text+'</p>'+
      (status===200?'<form method="post"><button type="submit">Продолжить в Яндексе</button></form>':'')+'</main>');
  };
  const redirect=b=>{res.setHeader('Set-Cookie',b.cookieName+'='+b.binding+'; HttpOnly; SameSite=Lax; Path='+CALLBACK+'; Max-Age=600');res.statusCode=303;res.setHeader('Location',b.url);return res.end();};
  let callbackRequest=false,passportCallback=false;
  try {
    const u=new URL(req.url,ORIGIN);
    if (!['localhost:3000','127.0.0.1:3000'].includes(req.headers.host) || u.origin!==ORIGIN || u.pathname!==CALLBACK||u.searchParams.get('integration')!=='webmaster') return send(404,{error:'not_found'});
    const phase=u.searchParams.get('phase')||'callback';if(!['start','passport-launch','callback','api'].includes(phase))return send(404,{error:'not_found'});callbackRequest=phase==='callback';
    for(const k of new Set(u.searchParams.keys()))if(u.searchParams.getAll(k).length!==1)throw fail('invalid_state');
    if(phase==='passport-launch'){
      const ticket=u.searchParams.get('ticket');
      if(req.headers.host!=='localhost:3000'||u.searchParams.size!==3||!/^[\w-]{43}$/.test(ticket||''))return send(404,{error:'not_found'});
      if(!['GET','POST'].includes(req.method)){res.setHeader('Allow','GET, POST');return send(405,{error:'method_not_allowed'});}
      if(req.method==='POST'&&(req.headers.origin!==ORIGIN||req.headers['sec-fetch-site']==='cross-site'))
        return passportLaunchPage(403,'Вход можно подтвердить только на странице GURU. Вернитесь в Паспорт проекта.');
      if(!service.passportLaunchReady(ticket))
        return passportLaunchPage(410,'Эта ссылка больше недоступна. Если страница Яндекса уже открылась, завершите вход там. Иначе вернитесь к исходной вкладке GURU и у нужного источника выберите «Подробности» → «Авторизовать заново» или «Подключить».');
      if(req.method==='GET')return passportLaunchPage(200,'Вход ещё не начат. Нажмите кнопку ниже, чтобы открыть страницу Яндекса.');
      return redirect(service.begin(ticket,true));
    }
    if (phase==='start' || phase==='callback') {
      if(req.method!=='GET')return send(405,{error:'method_not_allowed'});
      if(phase==='start'){if(u.searchParams.size!==3||!u.searchParams.has('ticket'))throw fail('authorization_expired');return redirect(service.begin(u.searchParams.get('ticket'),false));}
      const cookie=service.oauthCookieName(u.searchParams.get('state'))+'=';
      passportCallback=cookie!==OAUTH_COOKIE+'=';
      const cookies=String(req.headers.cookie||'').split(';').map(v=>v.trim()).filter(v=>v.startsWith(cookie));
      const grant=await service.callback(u.searchParams,cookies.length===1?cookies[0].slice(cookie.length):'');
      res.setHeader('Set-Cookie',cookie+'; HttpOnly; SameSite=Lax; Path='+CALLBACK+'; Max-Age=0');
      if(grant.central || grant.source && grant.source!=='webmaster')return html('Авторизация сохранена. Доступ к ресурсу и наличие статистики пока не проверены. Откройте Паспорт проекта.','',true);
      return html('Подключено. Яндекс подтвердил доступ к API и права на выбранный сайт.');
    }
    if(req.method!=='POST')return send(405,{error:'method_not_allowed'});
    if(req.headers.origin!==ORIGIN||req.headers['x-guru-webmaster']!=='1'||!/^application\/json(?:;|$)/i.test(req.headers['content-type']||'')||req.headers['sec-fetch-site']==='cross-site')return send(403,{error:'forbidden'});
    const actions={status:service.status,check:service.check,configure:service.configure,connect:service.prepare,data:service.data,recrawl:service.recrawl,disconnect:service.disconnect,'passport-status':service.passportStatus,'passport-connect':service.passportConnect,'passport-fetch':service.passportFetch,'passport-discover':service.passportDiscover,'passport-bind':service.passportBind};
    const action=actions[req.body?.action];if(!Object.hasOwn(actions,req.body?.action))return send(400,{error:'invalid_action'});
    const value=await action(req.body);return send(200,{ok:true,...value});
  } catch(e) {
    const code=Object.hasOwn(messages,e.code)?e.code:['invalid_steps','invalid_project','invalid_site','invalid_client_id','unsupported_application','client_not_configured','authorization_expired','authorization_busy','changed_connection','permission_missing','rate_limit','api_unavailable','api_schema','oauth_exchange_failed','oauth_invalid_tokens','vault_write_failed','vault_corrupt','vault_record_too_large','application_limit','invalid_source','invalid_period','counter_required','resource_mismatch','direct_access_required','account_required','budget_required','cloud_setup_required','wordstat_historical_only','report_pending','binding_required','binding_mismatch','binding_proof_invalid','resource_in_other_project','account_mismatch','account_identity_required','goal_access_missing','campaign_access_missing','advertiser_outside_account','advertiser_not_delegated','main_mirror_mismatch','inventory_partial','shared_read_only'].includes(e.code)?e.code:'connection_error';
    if(callbackRequest)return html(messages[code]||'Подключение не завершено. Вернитесь в GURU и проверьте настройки подключения.',code,passportCallback);
    return send(400,{ok:false,error:code,...(e.retryAfter?{retryAfter:e.retryAfter}:{}),message:messages[code]||'Не удалось выполнить действие. Проверьте подключение и повторите.'});
  }
}
}
const handler=createHandler(createService());
// Lets the per-request API wrapper detect an installed newer reader without a server restart.
const SOURCE_SHA256=crypto.createHash('sha256').update(require('node:fs').readFileSync(__filename)).digest('hex');
module.exports={createService,createHandler,handler,REDIRECT,DIRECT_OAUTH_CLIENT_ID,site,API_VERSION:3,SOURCE_SHA256};

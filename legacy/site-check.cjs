'use strict';
// Local, read-only HTTP/TLS probe. No cookies, proxy, browser cache or remote service.
const dns = require('node:dns').promises;
const net = require('node:net');
const http = require('node:http');
const https = require('node:https');
const tls = require('node:tls');
const { domainToASCII } = require('node:url');
const { createHash } = require('node:crypto');
const POLICY = 'public-site-v1';
const denied = new net.BlockList();
for (const [ip, bits] of [['0.0.0.0',8],['10.0.0.0',8],['100.64.0.0',10],['127.0.0.0',8],['169.254.0.0',16],['172.16.0.0',12],['192.0.0.0',24],['192.0.2.0',24],['192.88.99.0',24],['192.168.0.0',16],['198.18.0.0',15],['198.51.100.0',24],['203.0.113.0',24],['224.0.0.0',4],['240.0.0.0',4]]) denied.addSubnet(ip,bits,'ipv4');
for (const [ip,bits] of [['2001::',23],['2001:db8::',32],['2002::',16],['3fff::',20]]) denied.addSubnet(ip,bits,'ipv6');
function publicAddress(ip) {
  const family = net.isIP(ip);
  if (family === 4) return !denied.check(ip,'ipv4');
  // Conservative global unicast only: also excludes mapped IPv4/NAT64/link-local.
  return family === 6 && /^[23][0-9a-f]{3}:/i.test(ip) && !denied.check(ip,'ipv6');
}
function target(raw) {
  if (typeof raw !== 'string' || raw.length > 2048) throw Error('invalid_domain');
  const u = new URL(/^https?:\/\//i.test(raw) ? raw : `https://${raw}`);
  const host = domainToASCII(u.hostname).toLowerCase();
  if (!['http:','https:'].includes(u.protocol) || u.username || u.password || u.port || net.isIP(host) ||
      host.length > 253 || !host.includes('.') || !host.split('.').every(p => /^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/.test(p)) ||
      /\.(localhost|local|internal|lan|home|test|invalid|onion|arpa)$/i.test(host)) throw Error('invalid_domain');
  const bare = host.replace(/^www\./,'');
  return { url: `https://${host}/`, host, hosts: [bare,`www.${bare}`], policy: POLICY };
}
function certificate(socket, host, now = Date.now()) {
  const cert = socket.getPeerCertificate();
  if (!cert?.raw) return null;
  const from = Date.parse(cert.valid_from), until = Date.parse(cert.valid_to);
  const error = socket.authorized ? '' : String(socket.authorizationError || 'TLS_UNAUTHORIZED');
  const match = !tls.checkServerIdentity(host, cert);
  const valid = Number.isFinite(from) && Number.isFinite(until) ? now >= from && now < until : null;
  const trust = socket.authorized || error === 'ERR_TLS_CERT_ALTNAME_INVALID' ? true
    : /SELF_SIGNED|UNABLE_TO_VERIFY|UNABLE_TO_GET_ISSUER|CERT_UNTRUSTED|CERT_REJECTED/.test(error) ? false : null;
  return { valid, match, trust, validFrom: Number.isFinite(from) ? new Date(from).toISOString() : null,
    validTo: Number.isFinite(until) ? new Date(until).toISOString() : null,
    days: Number.isFinite(until) ? Math.floor((until-now)/86400000) : null,
    fingerprint: cert.fingerprint256 || '', issuer: cert.issuer?.O || cert.issuer?.CN || '',
    subject: cert.subject?.CN || '', san: cert.subjectaltname || '', authorized: socket.authorized, error,
    protocol: socket.getProtocol() };
}
function requestOnce(url, address, signal, options = {}) {
  return new Promise((resolve, reject) => {
    let settled = false, socket, req, agent;
    const finish = (error, value) => {
      if (settled) return; settled = true;
      signal.removeEventListener('abort',abort);
      error ? reject(error) : resolve(value);
      req?.destroy(); socket?.destroy(); agent?.destroy();
    };
    const abort = () => finish(Object.assign(Error('timeout'),{code:'ABORT_ERR'}));
    signal.addEventListener('abort',abort,{once:true});
    if(signal.aborted) { abort(); return; }
    const lookup = (_host,options,cb) => options.all ? cb(null,[address]) : cb(null,address.address,address.family);
    const send = (cert = null) => {
      if(settled) return;
      const secure = url.protocol==='https:';
      if(secure) {
        agent=new https.Agent({keepAlive:false});
        agent.createConnection=(_options,cb)=>{cb(null,socket);};
      }
      req=(secure ? https : http).request(url,{
        method:'GET', agent:agent || false, signal, lookup, maxHeaderSize:16384,
        headers:{'User-Agent':'GURU-Site-Check/1','Cache-Control':'no-cache, no-store, max-age=0',Pragma:'no-cache',Accept:'text/html,application/xml,text/plain,*/*;q=0.1','Accept-Encoding':'identity'}
      },res=>{
        const value={url:url.href,code:res.statusCode,location:res.headers.location || '',certificate:cert,ip:address.address};
        if(!options.body || res.statusCode!==200) { finish(null,value); return; }
        value.headers={type:String(res.headers['content-type'] || ''),robots:String(res.headers['x-robots-tag'] || ''),encoding:String(res.headers['content-encoding'] || '')};
        let size=0; const chunks=[],limit=options.maxBytes || 524288;
        res.on('data',chunk=>{size+=chunk.length;if(size>limit){finish(null,{...value,bytes:size,truncated:true});return;}chunks.push(chunk);});
        res.on('end',()=>{try {
          const charset=/charset=["']?([^;"'\s]+)/i.exec(value.headers.type)?.[1] || 'utf-8';
          const body=new TextDecoder(charset,{fatal:true}).decode(Buffer.concat(chunks));
          finish(null,{...value,body,bytes:size});
        } catch {finish(null,{...value,encodingError:true,bytes:size});}});
        res.on('error',error=>finish(error));
        res.on('aborted',()=>finish(Error('network')));
      });
      if(!secure) req.on('socket',s=>s.once('connect',()=>{
        if(s.remoteAddress?.replace(/^::ffff:/,'')!==address.address) req.destroy(Error('address_changed'));
      }));
      req.on('error',error=>finish(error));req.end();
    };
    if(url.protocol!=='https:') { send(); return; }
    // No HTTP request is constructed until TLS trust, dates AND hostname pass.
    socket=tls.connect({host:url.hostname,port:Number(url.port)||443,servername:url.hostname,lookup,
      rejectUnauthorized:false,ALPNProtocols:['http/1.1']},()=>{
      if(settled) return;
      if(socket.remoteAddress?.replace(/^::ffff:/,'')!==address.address) { finish(Error('address_changed')); return; }
      const cert=certificate(socket,url.hostname);
      if(!socket.authorized || !cert?.valid || !cert.match) {
        finish(null,{url:url.href,code:null,certificate:cert,ip:address.address,error:'tls_invalid'});return;
      }
      send(cert);
    });
    socket.on('error',error=>finish(error));
  });
}
function failure(code) {
  return { code, message: {
    tls_invalid: 'Сертификат не прошёл проверку TLS. Проверьте домен, срок и полную цепочку на хостинге.',
    http_error: 'Сайт вернул ошибку HTTP. Исправьте публикацию страницы или ошибку сервера на хостинге.',
    redirect_loop: 'Обнаружен цикл переадресаций. Уберите взаимные переходы HTTP/HTTPS или WWW на хостинге.',
    redirect_limit: 'Слишком много переходов. Сократите цепочку переадресаций на хостинге.',
    redirect_target: 'Переадресация ведёт за пределы домена проекта или использует небезопасный адрес. Проверьте правила на хостинге.',
    redirect_wrong: 'Варианты адреса не сходятся к основному HTTPS-адресу из Паспорта. Согласуйте основной адрес и правила переадресаций.',
    private_address: 'DNS содержит непубличный адрес: безопасная проверка остановлена. Проверьте публичную DNS-запись.',
    invalid_domain: 'Укажите публичный домен без логина и нестандартного порта в Паспорте проекта.',
    timeout: 'Время проверки истекло. Проверьте подключение к сети и повторите проверку.',
    network: 'Сеть или DNS недоступны для проверки. Проверьте подключение и повторите.',
    request_limit: 'Достигнут лимит запросов. Проверьте длинные цепочки и повторите.',
  }[code] || 'Не удалось получить достоверный ответ. Повторите проверку.' };
}
async function probe(raw, dependencies = {}) {
  const t = target(raw), started = Date.now(), checkedAt = new Date(started).toISOString();
  const resolve = dependencies.resolve || (host => dns.lookup(host,{all:true,verbatim:true}));
  const request = dependencies.request || requestOnce;
  const totalMs = dependencies.totalMs || 20000, hopMs = dependencies.hopMs || 4000;
  let count = 0;
  const chains = [], issues = [];
  async function walk(start) {
    const chain = { start, hops: [], result: 'unknown' }; chains.push(chain);
    const seen = new Set(); let current = new URL(start);
    try {
      for (let hop=0; hop<6; hop++) {
        if (!t.hosts.includes(current.hostname) || !['http:','https:'].includes(current.protocol) || current.username || current.password || current.port || current.href.length>4096)
          throw Error('redirect_target');
        if (seen.has(current.href)) throw Error('redirect_loop');
        seen.add(current.href);
        if (count >= 20) throw Error('request_limit');
        if (Date.now()-started >= totalMs) throw Error('timeout');
        count++;
        const controller = new AbortController();
        let timer;
        const bound = new Promise((_,reject) => { timer=setTimeout(()=>{controller.abort();reject(Error('timeout'));}, Math.min(hopMs,totalMs-(Date.now()-started))); });
        let result;
        try {
          result = await Promise.race([bound,(async()=>{
            const addresses = await resolve(current.hostname);
            if (!addresses.length || addresses.some(a=>!publicAddress(a.address))) throw Error('private_address');
            return request(current,addresses[0],controller.signal);
          })()]);
        } finally { clearTimeout(timer); controller.abort(); }
        chain.hops.push(result);
        if (result.error) throw Error(result.error);
        if ([301,302,303,307,308].includes(result.code)) {
          if (!result.location) throw Error('redirect_wrong');
          const next=new URL(result.location,current);next.hash='';
          if(!t.hosts.includes(next.hostname) || !['http:','https:'].includes(next.protocol) || next.username || next.password || next.port) throw Error('redirect_target');
          if(current.protocol==='https:' && next.protocol!=='https:') throw Error('redirect_wrong');
          current=next; continue;
        }
        chain.finalUrl=current.href; chain.code=result.code;
        if (result.code<200 || result.code>=300) throw Error('http_error');
        if (current.protocol!=='https:') throw Error('redirect_wrong');
        chain.result='passed'; return;
      }
      throw Error('redirect_limit');
    } catch (e) {
      const code = e.message in {tls_invalid:1,http_error:1,redirect_loop:1,redirect_limit:1,redirect_target:1,redirect_wrong:1,private_address:1,timeout:1,request_limit:1} ? e.message : 'network';
      chain.error=failure(code); chain.result=['tls_invalid','http_error','redirect_loop','redirect_limit','redirect_wrong'].includes(code)?'failed':'unknown';
      if(code==='tls_invalid') {
        const cert=chain.hops.at(-1)?.certificate, reasons=[];
        if(cert?.valid===false) reasons.push(Date.parse(cert.validTo)<=Date.now()
          ? 'Срок сертификата истёк. Продлите или переиздайте сертификат на хостинге.'
          : 'Срок действия сертификата ещё не начался. Проверьте часы компьютера и даты сертификата на хостинге.');
        if(cert?.match===false) reasons.push('Сертификат не соответствует домену '+current.hostname+'. Установите сертификат для этого имени или исправьте адрес в Паспорте.');
        if(cert?.trust===false) reasons.push('Цепочка сертификатов не доверена или неполна. Установите на хостинге сертификат доверенного УЦ с полной цепочкой.');
        if(reasons.length) chain.error.message=reasons.join(' ');
      }
      issues.push({...chain.error,url:chain.start});
    }
  }
  const bare=t.host.replace(/^www\./,'');
  for (const url of [...new Set([t.url,`http://${bare}/`,`https://${bare}/`,`http://www.${bare}/`,`https://www.${bare}/`])]) await walk(url);
  const main=chains[0];
  // The actual main page may legitimately redirect to /ru/ or another path.
  // All successful entry variants must converge on that same final HTTPS URL.
  if(main.result==='passed') for(const c of chains.slice(1)) {
    if(c.result==='passed' && c.finalUrl!==main.finalUrl) {
      c.result='failed';c.error=failure('redirect_wrong');issues.push({...c.error,url:c.start});
    }
  }
  const cert=main.hops.find(h=>h.certificate)?.certificate || null;
  const certs=chains.flatMap(c=>c.hops.filter(h=>h.certificate).map(h=>({url:h.url,...h.certificate})));
  const failed=chains.some(c=>c.result==='failed'), all=chains.every(c=>c.result==='passed');
  return { version:1, policy:POLICY, target:t.url, checkedAt, completedAt:new Date().toISOString(),
    result:failed?'failed':all?'passed':'unknown',
    https:main.hops.length>0 && main.hops.every(h=>h.certificate?.authorized && h.certificate.valid && h.certificate.match) && main.code>=200 && main.code<300 ? 'passed' : main.result==='failed'?'failed':'unknown',
    certificate:cert, certificates:certs, httpCode:main.code ?? main.hops.at(-1)?.code ?? null,
    redirects:chains.slice(1).every(c=>c.result==='passed') && main.result==='passed'?'passed':failed?'failed':'unknown',
    chains, issues, requests:count, durationMs:Date.now()-started,
    limits:{totalMs,maxRequests:20,maxHops:6},
    note:'Проверка доверия средствами Node.js и его хранилища CA. Это не оценка безопасности сервера, не проверка отзыва сертификата и не сканирование TLS 1.0/1.1. Старые URL страниц не проверяются без их списка.' };
}
module.exports = { POLICY, target, publicAddress, certificate, requestOnce, probe, failure };

// Page diagnostics extend the same pinned HTTP/TLS transport. No remote writes.
const PAGE_POLICY='public-pages-v1';
function pageUrl(raw, base) {
  if(typeof raw!=='string' || raw.length>2048) throw Error('invalid_domain');
  const u=new URL(raw);const t=target(base);
  if(!t.hosts.includes(u.hostname) || u.username || u.password || u.port || !['http:','https:'].includes(u.protocol)) throw Error('redirect_target');
  u.hash='';return u.href;
}
function decodeEntities(s) {
  return s.replace(/&(#x[0-9a-f]+|#\d+|amp|quot|apos|lt|gt);/gi,(all,n)=>{
    if(n[0]==='#'){const v=n[1].toLowerCase()==='x'?parseInt(n.slice(2),16):Number(n.slice(1));return v>0&&v<=0x10ffff?String.fromCodePoint(v):all;}
    return {amp:'&',quot:'"',apos:"'",lt:'<',gt:'>'}[n.toLowerCase()];
  });
}
function htmlFacts(body, url, header='') {
  // Tokenize quoted attributes; scripts/comments cannot manufacture meta tags.
  const source=body.replace(/<!--[\s\S]*?(?:-->|$)/g,'').replace(/<(script|style|textarea|title)\b[^>]*>[\s\S]*?(?:<\/\1\s*>|$)/gi,'');
  const tags=source.match(/<(?:meta|link|base)\b(?:[^>"']|"[^"]*"|'[^']*')*>/gi) || [];
  const directives=[];const canonicals=[];let base=url,baseSeen=false,uncertain=false;
  for(const tag of tags){
    const attrs={};for(const m of tag.replace(/^<\w+\b/,'').matchAll(/([^\s=<>/'"]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))/g)){
      const key=m[1].toLowerCase();if(key in attrs)uncertain=true;else attrs[key]=decodeEntities(m[2]??m[3]??m[4]??'');
    }
    if(/^<base\b/i.test(tag)&&attrs.href&&!baseSeen){baseSeen=true;try{base=new URL(attrs.href,url).href}catch{uncertain=true}}
    if(/^<meta\b/i.test(tag)&&['robots','yandex','yandexbot'].includes((attrs.name||'').toLowerCase()))directives.push(attrs.content||'');
    if(/^<link\b/i.test(tag)&&(attrs.rel||'').toLowerCase().split(/\s+/).includes('canonical')){if(attrs.href)canonicals.push(attrs.href);else uncertain=true;}
  }
  // X-Robots-Tag may scope subsequent comma-separated directives to a bot.
  let applies=true;
  for(const part of header.split(',')){const scope=/^\s*([\w-]+)\s*:\s*(.*)$/.exec(part);if(scope){applies=['robots','yandex','yandexbot'].includes(scope[1].toLowerCase());if(applies)directives.push(scope[2]);}else if(applies)directives.push(part);}
  const noindex=directives.some(v=>v.toLowerCase().split(/[\s,;]+/).some(d=>d==='noindex'||d==='none'));
  const resolved=[];for(const raw of canonicals){try{resolved.push(new URL(raw,base).href)}catch{uncertain=true}}
  // A project link is metadata only: do not change any SEO result or trust a script/comment.
  const metadataSource=body.replace(/<!--[\s\S]*?(?:-->|$)/g,'\u0000').replace(/<(script|style|textarea|title|xmp|iframe|noembed|noframes|noscript)(?=[\t\n\f\r />])(?:[^>"']|"[^"]*"|'[^']*')*>[\s\S]*?(?:<\/\1[\t\n\f\r ]*>|$)/gi,'\u0000').replace(/<plaintext(?=[\t\n\f\r />])[\s\S]*$/i,'\u0000').replace(/<!doctype[\t\n\f\r ]+html[\t\n\f\r ]*>/gi,'\u0000');
  const projectIds=[];let templateDepth=0,metadataUncertain=false,lastTagEnd=0;
  for(const match of metadataSource.matchAll(/<\/?[A-Za-z][\w:-]*(?=[\t\n\f\r />])(?:[^>"']|"[^"]*"|'[^']*')*>/g)){
    const tag=match[0];if(metadataSource.slice(lastTagEnd,match.index).includes('<'))metadataUncertain=true;lastTagEnd=match.index+tag.length;
    if(/^<template(?=[\t\n\f\r />])/i.test(tag)){templateDepth++;continue}
    if(/^<\/template(?=[\t\n\f\r >])/i.test(tag)){templateDepth=Math.max(0,templateDepth-1);continue}
    if(templateDepth||!/^<div(?=[\t\n\f\r />])/i.test(tag))continue;
    const raw=tag.replace(/^<div/i,'').slice(0,-1),attrs={},seen=new Set();let duplicate=false,offset=0,complete=true;
    const attribute=/[\t\n\f\r ]*([^\t\n\f\r /=>\x00"'<>]+)(?:[\t\n\f\r ]*=[\t\n\f\r ]*(?:"([^"]*)"|'([^']*)'|([^\t\n\f\r "'=<>`]+)))?/gy;
    while(offset<raw.length){
      if(/^[\t\n\f\r ]*\/?[\t\n\f\r ]*$/.test(raw.slice(offset)))break;
      attribute.lastIndex=offset;const m=attribute.exec(raw);if(!m){complete=false;metadataUncertain=true;break}offset=attribute.lastIndex;
      const key=m[1].toLowerCase();if(seen.has(key))duplicate=true;seen.add(key);attrs[key]=decodeEntities(m[2]??m[3]??m[4]??'');
    }
    if(attrs.id==='allrecords')projectIds.push(complete&&!duplicate&&/^[1-9]\d{0,17}$/.test(attrs['data-tilda-project-id']||'')?attrs['data-tilda-project-id']:'');
  }
  if(metadataSource.slice(lastTagEnd).includes('<'))metadataUncertain=true;
  return {noindex,directives,canonicals:[...new Set(resolved)],uncertain,...(!metadataUncertain&&projectIds.length===1&&projectIds[0]?{tildaProjectId:projectIds[0]}:{})};
}
// Publication hints only. No script execution and no consent verdict from HTML.
function cookieSignals(body, url, expectedUrls = [], metrikaIds = null) {
  const links = new Set();
  const banners = new Set(), actions = new Set(), integrations = new Set();
  const custom = { gated: 0, unmarked: 0 };
  let templateDepth = 0, reopenLink = false, reopenWidget = false, webvisor = false;
  // Legal signals from the same tags: personal-data forms, consent checkboxes and
  // their default state, consent/policy links inside forms, third-party services.
  const external = new Set(), consentLinks = new Set();
  const forms = { total: 0, personal: 0, consent: 0, preChecked: 0, bare: 0 };
  let form = null;
  const closeForm = () => {
    if (!form) return;
    if (form.personal) forms.personal++;
    if (form.consent) forms.consent++;
    if (form.preChecked) forms.preChecked++;
    if (form.personal && !form.consent) forms.bare++;
    form = null;
  };
  const visible = (index) => body.slice(index, index + 600).replace(/<script[\s\S]*?<\/script\s*>/gi, " ")
    .replace(/<[^>]*>/g, " ").replace(/\s+/g, " ").slice(0, 200);
  const consentText = /соглас|consent|персональн|politik|polic|конфиденц|privacy/i;
  if (/uploadcare|ucarecdn|t-upwidget/i.test(body)) external.add("uploadcare");
  const tokens = /<!--[\s\S]*?(?:-->|$)|<(script|style|textarea|title|xmp|iframe|noembed|noframes|noscript|plaintext)(?=[\s/>])(?:[^>"']|"[^"]*"|'[^']*')*>([\s\S]*?)(?:<\/\1\s*>|$)|<\/?[a-z][\w:-]*(?=[\s/>])(?:[^>"']|"[^"]*"|'[^']*')*>/gi;
  for (const m of body.matchAll(tokens)) {
    const tag = m[0];
    if (tag.startsWith("<!--")) continue;
    if (/^<template[\s>]/i.test(tag)) { templateDepth++; continue; }
    if (/^<\/template[\s>]/i.test(tag)) { templateDepth = Math.max(0, templateDepth - 1); continue; }
    if (templateDepth) continue;
    const open = m[1] ? /^<[a-z]+(?:[^>"']|"[^"]*"|'[^']*')*>/i.exec(tag)?.[0] || "" : tag;
    const attrs = Object.fromEntries([...open.replace(/^<\/?[\w:-]+/, "").matchAll(
      /([^\s=<>/'"]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))/g
    )].map(attr => [attr[1].toLowerCase(), decodeEntities(attr[2] ?? attr[3] ?? attr[4])]));
    if (m[1]?.toLowerCase() === "script") {
      const code = [attrs.src, attrs["data-src"], m[2]].filter(Boolean).join("\n");
      if (/\bwebvisor\s*:\s*(?:true|!0|1)\b/.test(code)) webvisor = true;
      if (/fonts\.googleapis\.com|fonts\.gstatic\.com/i.test(code)) external.add("google_fonts");
      if (/google\.com\/recaptcha|gstatic\.com\/recaptcha/i.test(code)) external.add("recaptcha");
      if (/code\.jivo(?:site)?\.(?:ru|com)|jivosite/i.test(code)) external.add("jivo");
      if (/static\.tildacdn\.|tildaapi\.com/i.test(code)) external.add("tilda");
      if (metrikaIds && (!attrs.type || /^(?:text\/(?:plain|javascript)|application\/javascript|module)$/i.test(attrs.type))) {
        for (const match of (m[2] || '').matchAll(/\bym\s*\(\s*([1-9]\d{0,15})\s*,\s*['"]init['"]/g)) {
          if (metrikaIds.size < 30) metrikaIds.add(match[1]);
        }
      }
      const known = [
        ["metrika", /mc\.yandex\.(?:ru|com)\/metrika\/|\bym\s*\(\s*\d+\s*,|\bmetrikaCounterId\b/i],
        ["google", /googletagmanager\.com\/(?:gtag|gtm)\b|\bgtag\s*\(\s*['"]config/i],
        ["vk", /(?:vk\.com\/js\/api\/openapi|top-fwz1\.mail\.ru\/js\/code\.js|\bVK\.Retargeting\b)/i],
        ["meta", /connect\.facebook\.net\/[^\s"']*fbevents\.js|\bfbq\s*\(\s*['"]init/i],
      ].filter(([, pattern]) => pattern.test(code));
      for (const [id] of known) integrations.add(id);
      const category = attrs["data-tilda-cookie-type"];
      const deferred = !attrs.src && Boolean(attrs["data-src"]) || !attrs.src && attrs.type === "text/plain";
      if (["analytics", "advertising", "custom"].includes(category) && deferred &&
          attrs["data-tilda-cookie-consent"] !== "accepted") custom.gated++;
      else if (known.length || category || attrs["data-src"] || (/\bdocument\.cookie\s*=/i.test(m[2] || "") &&
          !TILDA_CONSENT_SCRIPTS.has(tildaScriptDigest(m[2]))))
        custom.unmarked++;
      continue;
    }
    if (m[1]?.toLowerCase() === "iframe" && /youtube(?:-nocookie)?\.com|youtu\.be/i.test(attrs.src || "")) external.add("youtube");
    if (m[1]) continue;
    if (/^<link(?=[\s>])/i.test(tag) && /fonts\.googleapis\.com|fonts\.gstatic\.com/i.test(attrs.href || "")) external.add("google_fonts");
    if (/^<form(?=[\s>])/i.test(tag)) { closeForm(); forms.total++; form = { personal: false, consent: false, preChecked: false }; }
    else if (/^<\/form[\s>]/i.test(tag)) closeForm();
    else if (form && /^<input(?=[\s>])/i.test(tag)) {
      const type = String(attrs.type || "text").toLowerCase(), name = `${attrs.name || ""} ${attrs.placeholder || ""}`;
      if (type === "tel" || type === "email" || type !== "hidden" && /(?:^|[\s_-])(?:phone|e-?mail|name|tel)(?:$|[\s_\]-])|телефон|почт|имя/i.test(name)) form.personal = true;
      if (type === "checkbox" && consentText.test(`${name} ${visible(m.index + tag.length)}`)) {
        form.consent = true;
        if (/\schecked(?=[\s/>=])/i.test(tag.replace(/"[^"]*"|'[^']*'/g, ""))) form.preChecked = true;
      }
    }
    if (form && url && /^<a(?=[\s>])/i.test(tag) && attrs.href && consentText.test(`${attrs.href} ${visible(m.index + tag.length).slice(0, 80)}`)) {
      try {
        const link = new URL(attrs.href, url);
        link.hash = "";
        if (/^https?:$/.test(link.protocol) && consentLinks.size < 10) consentLinks.add(link.href);
      } catch {}
    }
    if (/^<a(?=[\s>])/i.test(tag) && attrs.href === "#opencookiebanner") reopenLink = true;
    if (url && /^<a(?=[\s>])/i.test(tag) && attrs.href) {
      try {
        const link = new URL(attrs.href, url);
        link.hash = "";
        if (expectedUrls.includes(link.href)) links.add(link.href);
      } catch {}
    }
    const id = attrs["data-record-type"];
    const classes = new Set((attrs.class || "").split(/\s+/));
    if (["972", "657", "886", "887"].includes(id) && classes.has("t-rec")) banners.add("T" + id);
    if (classes.has("t972__widget-button")) reopenWidget = true;
    for (const action of ["accept", "reject", "settings"]) {
      if (classes.has("t972__" + action + "-btn")) actions.add(action);
    }
  }
  closeForm();
  return { banners: [...banners].sort(), actions: banners.has("T972") ? [...actions].sort() : [],
    integrations: [...integrations].sort(), webvisor, external: [...external].sort(),
    forms: { ...forms, links: [...consentLinks].sort() }, ...custom, ...(banners.has("T972") ? { reopen: reopenLink || reopenWidget } : {}),
    ...(url ? { links: [...links].sort() } : {}) };
}

// Read-only replay of the downloaded HTML. Chrome cannot reach the site or third parties.
// Only the selected document and the pre-fetched Tilda core are fulfilled over its private pipe.
const TILDA_CONSENT_SCRIPTS = new Set([
  // SHA-256 of the official T972 runtime and bootstrap from https://tilda.cc/ru/ (2026-11-26).
  "2QNO8baqn/8iwq+RNsWbLxB93K35Nym7S9CXPta9YL4=",
  "Y+YTq5AP+W8CsJjWvq/Rdg73AD8GnQ9/37KSlLfdzZg=",
]);
function tildaScriptDigest(code) {
  return createHash('sha256').update(code.replace(/\r\n?/g, '\n')).digest('base64');
}
async function replayTildaConsent(page, core, { timeout = 7500, trustedScripts = TILDA_CONSENT_SCRIPTS } = {}) {
  const { mkdtemp, rm } = require('node:fs/promises');
  const { join } = require('node:path');
  const { tmpdir } = require('node:os');
  const { spawn } = require('node:child_process');
  const scripts = [...page.body.matchAll(/<script(?:\s[^>]*)?>([\s\S]*?)<\/script\s*>/gi)].map(match => match[1]);
  const allowedSetup = code => {
    if (/^\s*window\.dataLayer\s*=\s*window\.dataLayer\s*\|\|\s*\[\s*\]\s*;?\s*$/.test(code)) return true;
    const normalized = code.replace(/\s+/g, "").replace(/"/g, "'");
    return /^t_onReady\(function\(\)\{(?:setTimeout\(function\(\)\{)?t_onFuncLoad\('t972_init',function\(\)\{t972_init\('#(?:rec\d{1,22}|cookiebanner)'\);?\}\);?(?:\},500\);?)?\}\);?$/.test(normalized);
  };
  const matched = scripts.filter(code => trustedScripts.has(tildaScriptDigest(code)));
  if (!matched.some(code => /function\s+t972_init\s*\(/.test(code))) return null;
  const hashes = new Set(scripts.filter(code => matched.includes(code) || allowedSetup(code))
    .map(code => "'sha256-" + tildaScriptDigest(code) + "'"));
  if (hashes.size > 8) return null;
  const executable = process.platform === 'darwin'
    ? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome' : '/usr/bin/google-chrome';
  const profile = await mkdtemp(join(tmpdir(), 'guru-cookie-runtime-'));
  const child = spawn(executable, [
    '--headless', '--remote-debugging-pipe', '--disable-background-networking', '--disable-extensions',
    '--no-first-run', '--no-default-browser-check', '--disable-quic', '--disable-sync',
    '--proxy-server=http://127.0.0.1:9', '--proxy-bypass-list=<-loopback>',
    '--host-resolver-rules=MAP * ~NOTFOUND', '--force-webrtc-ip-handling-policy=disable_non_proxied_udp',
    '--user-data-dir=' + profile, 'about:blank',
  ], { stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'] });
  const pending = new Map();
  const result = { accept: null, reject: null, reopen: null, persists: null, deferred: null };
  let buffer = '', serial = 0, sessionId, stopped = false, acceptPersisted = null, acceptedDeferred = null;
  const stop = () => {
    stopped = true;
    for (const task of pending.values()) task.reject(Error('browser_unavailable'));
    pending.clear();
    child.kill('SIGKILL');
  };
  const timer = setTimeout(stop, timeout);
  const exited = new Promise(resolve => child.once('close', resolve));
  child.on('error', stop);
  child.once('exit', stop);
  child.stdio[3].on('error', stop);
  child.stdio[4].on('error', stop);
  const send = (method, params = {}, session = sessionId) => new Promise((resolve, reject) => {
    if (stopped) return reject(Error('browser_unavailable'));
    const id = ++serial;
    pending.set(id, { resolve, reject });
    child.stdio[3].write(JSON.stringify({ id, method, params, ...(session ? { sessionId: session } : {}) }) + '\0');
  });
  const csp = "default-src 'none'; script-src " + [...hashes, core?.url].filter(Boolean).join(' ') +
    "; style-src 'unsafe-inline'; form-action 'none'; sandbox allow-scripts allow-same-origin";
  const fulfill = (requestId, body, headers) => send('Fetch.fulfillRequest', {
    requestId, responseCode: 200, responseHeaders: Object.entries(headers).map(([name, value]) => ({ name, value })),
    body: Buffer.from(body).toString('base64'),
  });
  child.stdio[4].setEncoding('utf8');
  child.stdio[4].on('data', chunk => {
    buffer += chunk;
    let end;
    while ((end = buffer.indexOf('\0')) !== -1) {
      const message = JSON.parse(buffer.slice(0, end));
      buffer = buffer.slice(end + 1);
      const task = pending.get(message.id);
      if (task) {
        pending.delete(message.id);
        if (message.error) task.reject(Error('browser_command'));
        else task.resolve(message.result);
      }
      if (message.method !== 'Fetch.requestPaused') continue;
      const { request, requestId, resourceType, frameId } = message.params;
      let reply;
      if (request.method === 'GET' && resourceType === 'Document' && frameId === rootFrame && request.url === page.url)
        reply = fulfill(requestId, page.body, { 'Content-Type': 'text/html; charset=utf-8', 'Content-Security-Policy': csp });
      else if (core && request.method === 'GET' && resourceType === 'Script' && request.url === core.url)
        reply = fulfill(requestId, core.body, { 'Content-Type': 'application/javascript; charset=utf-8' });
      else reply = send('Fetch.failRequest', { requestId, errorReason: 'BlockedByClient' });
      void reply.catch(() => {});
    }
  });
  let rootFrame;
  const expression = String.raw`(() => {
    const blocks = document.querySelectorAll('[data-record-type="972"] .t972');
    if (blocks.length !== 1 || typeof window.t972_init !== 'function') return null;
    const block = blocks[0];
    const accept = block.querySelector('.t972__accept-btn'), reject = block.querySelector('.t972__reject-btn');
    const opener = block.querySelector('.t972__widget-button') || document.querySelector('a[href="#opencookiebanner"]');
    const open = Boolean(block.querySelector('.t972__banner_show'));
    const cookies = document.cookie.split(/;\s*/);
    const scripts = [...document.querySelectorAll('script[data-tilda-cookie-type]')];
    const tagged = scripts.filter(script => ['analytics', 'advertising', 'custom'].includes(script.dataset.tildaCookieType));
    return { open, ready: document.readyState === 'complete' && Boolean(window.tildastatcookiegdpr), tagged: tagged.length,
      activated: tagged.filter(script => script.dataset.tildaCookieConsent === 'accepted').length, accept: Boolean(accept), reject: Boolean(reject),
      opener: Boolean(opener), rejected: cookies.includes('t_cookiesRejectAll=true'),
      accepted: cookies.includes('t_cookiesConsentGiven=true') && !cookies.includes('t_cookiesRejectAll=true') };
  })()`;
  const evaluate = async code => (await send('Runtime.evaluate', { expression: code, returnByValue: true })).result?.value;
  const observe = async predicate => {
    for (let attempt = 0; attempt < 20; attempt++) {
      const snapshot = await evaluate(expression);
      if (snapshot?.ready && predicate(snapshot)) return snapshot;
      await new Promise(resolve => setTimeout(resolve, 100));
    }
    return null;
  };
  const click = selector => evaluate('document.querySelector(' + JSON.stringify(selector) + ')?.click(); true');
  const openWidget = () => evaluate('(document.querySelector(\'[data-record-type="972"] .t972__widget-button\') || document.querySelector(\'a[href="#opencookiebanner"]\'))?.click(); true');
  try {
    const { targetId } = await send('Target.createTarget', { url: 'about:blank' });
    ({ sessionId } = await send('Target.attachToTarget', { targetId, flatten: true }));
    const { frameTree } = await send('Page.getFrameTree');
    rootFrame = frameTree.frame.id;
    await send('Fetch.enable', { patterns: [{ urlPattern: '*' }] });
    const go = () => send('Page.navigate', { url: page.url });
    await go();
    const first = await observe(s => s.open && !s.accepted && !s.rejected);
    if (!first) return result;
    if (first.accept) {
      await click('[data-record-type="972"] .t972__accept-btn');
      const accepted = await observe(s => s.accepted && !s.open);
      result.accept = Boolean(accepted);
      if (result.accept) {
        if (first.tagged) acceptedDeferred = !first.activated && accepted.activated === first.tagged;
        await go();
        const saved = await observe(s => s.accepted && !s.open);
        acceptPersisted = Boolean(saved);
        if (!saved) result.persists = false;
        if (saved?.opener && saved.reject) {
          await openWidget();
          if (await observe(s => s.open)) {
            await click('[data-record-type="972"] .t972__reject-btn');
            result.reopen = Boolean(await observe(s => s.rejected && !s.open));
          } else result.reopen = false;
        }
      }
    }
    if (first.reject) {
      await send('Network.clearBrowserCookies');
      await go();
      if (await observe(s => s.open && !s.accepted && !s.rejected)) {
        await click('[data-record-type="972"] .t972__reject-btn');
        const rejected = await observe(s => s.rejected && !s.open);
        result.reject = Boolean(rejected);
        if (rejected && acceptedDeferred !== null) result.deferred = acceptedDeferred && !rejected.activated;
        if (result.reject) {
          await go();
          const saved = Boolean(await observe(s => s.rejected && !s.open));
          if (!saved || acceptPersisted !== null) result.persists = saved && acceptPersisted;
        }
      }
    }
  } catch { /* Unavailable runtime leaves unobserved steps unknown. */ }
  finally {
    clearTimeout(timer);
    stop();
    await exited;
    await rm(profile, { recursive: true, force: true, maxRetries: 3 }).catch(() => {});
  }
  return result;
}

let tildaConsentActive = false;
async function tildaConsentRuntime(page, dependencies) {
  if (!['darwin', 'linux'].includes(process.platform) || tildaConsentActive) return null;
  if (dependencies.request || dependencies.resolve) return null;
  tildaConsentActive = true;
  try {
    const src = /<script\s+[^>]*?src=["'](https:\/\/static\.tildacdn\.(?:net|com|info)\/js\/tilda-scripts-3\.0\.min\.js)["']/i.exec(page.body)?.[1];
    let core = null;
    if (src) {
      const url = new URL(src);
      const signal = AbortSignal.timeout(3000);
      const addresses = await Promise.race([dns.lookup(url.hostname, { all: true }), new Promise((_, reject) =>
        signal.addEventListener('abort', () => reject(Error('timeout')), { once: true }))]);
      if (addresses.length && addresses.every(item => publicAddress(item.address))) {
        const response = await requestOnce(url, addresses[0], signal, { body: true, maxBytes: 250000 });
        if (response.code === 200 && response.body && /javascript/i.test(response.headers?.type)) core = response;
      }
    }
    return await replayTildaConsent(page, core);
  } catch { return null; }
  finally { tildaConsentActive = false; }
}

function robotsRules(text) {
  if(/<\s*(?:!doctype|html)\b/i.test(text)) throw Error('robots_format');
  const groups=[],sitemaps=[];let group=null,hasRules=false;
  for(const line of text.replace(/^\uFEFF/,'').split(/\r?\n/)){
    const m=/^\s*([^:#\s]+)\s*:\s*(.*?)\s*$/.exec(line.split('#')[0]);if(!m)continue;
    const key=m[1].toLowerCase(),value=m[2].trim();
    if(key==='sitemap'){sitemaps.push(value);continue}
    if(key==='user-agent'){if(!group||hasRules){group={agents:[],rules:[]};groups.push(group);hasRules=false}group.agents.push(value.toLowerCase());}
    else if(group&&['allow','disallow'].includes(key)){hasRules=true;if(value){if(value.length>1024)throw Error('robots_format');group.rules.push({allow:key==='allow',path:value});}}
  }
  return {groups,sitemaps};
}
function robotsAllowed(data, url) {
  const bot=data.groups.filter(g=>g.agents.includes('yandexbot'));
  const specific=bot.length?bot:data.groups.filter(g=>g.agents.includes('yandex'));
  const groups=specific.length?specific:data.groups.filter(g=>g.agents.includes('*'));
  const normalize=s=>s.replace(/[^\x00-\x7f]/gu,c=>encodeURIComponent(c)).replace(/%([0-9a-f]{2})/gi,(m,h)=>{const c=String.fromCharCode(parseInt(h,16));return /[A-Za-z0-9._~-]/.test(c)?c:m.toUpperCase()});
  const u=new URL(url),path=normalize(u.pathname+u.search);let winner=null;
  for(const g of groups)for(const rule of g.rules){
    const end=rule.path.endsWith('$'),v=normalize(end?rule.path.slice(0,-1):rule.path);
    const pattern='^'+v.split('*').map(p=>p.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')).join('.*')+(end?'$':'');
    if(new RegExp(pattern).test(path)){const size=v.replaceAll('*','').length;if(!winner||size>winner.size||size===winner.size&&rule.allow)winner={...rule,size};}
  }
  return {allowed:!winner||winner.allow,rule:winner?.path || '',agent:bot.length?'YandexBot':specific.length?'Yandex':'*'};
}
function sitemapFacts(xml) {
  // Strict, bounded subset; unsupported XML never becomes a successful check.
  if(/<!DOCTYPE|<!ENTITY/i.test(xml))throw Error('xml_unsupported');
  const stack=[],locations=[],entries=[],namespaces=new Map();let root='',loc='',rawLoc='',collect=false,closed=false,count=0,declarationSeen=false,namespaceSupported=true;
  const qname='[A-Za-z_][A-Za-z0-9_.-]*(?::[A-Za-z_][A-Za-z0-9_.-]*)?';
  const openTag=new RegExp('^<('+qname+')((?:\\s+'+qname+'\\s*=\\s*(?:"[^"<]*"|\'[^\'<]*\'))*)\\s*(/?)>$');
  const endTag=new RegExp('^</('+qname+')\\s*>$');
  const tokens=xml.match(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<!\[CDATA\[[\s\S]*?\]\]>|<[^>]*>|[^<]+/g)||[];
  if(tokens.join('')!==xml)throw Error('xml_format');
  const text=value=>{
    if(/[\u0000-\u0008\u000b\u000c\u000e-\u001f\uFFFE\uFFFF]/u.test(value)||/&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[0-9a-fA-F]+);)/.test(value)||value.includes(']]>'))throw Error('xml_format');
    for(const m of value.matchAll(/&#(x[0-9a-f]+|\d+);/gi)){const n=m[1][0].toLowerCase()==='x'?parseInt(m[1].slice(1),16):Number(m[1]);if(![9,10,13].includes(n)&&!(n>=32&&n<=0xd7ff||n>=0xe000&&n<=0xfffd||n>=0x10000&&n<=0x10ffff))throw Error('xml_format');}
    return decodeEntities(value);
  };
  for(const token of tokens){
    if(++count>100000)throw Error('xml_limit');
    if(collect&&!token.startsWith('</'))rawLoc+=token;
    if(token.startsWith('<!--')){if(token.slice(4,-3).includes('--')||token.slice(4,-3).endsWith('-'))throw Error('xml_format');continue;}
    if(token.startsWith('<?')){if(!/^<\?xml\s+version=(?:"1\.0"|'1\.0')(?:\s+encoding=(?:"[A-Za-z][A-Za-z0-9._-]*"|'[A-Za-z][A-Za-z0-9._-]*'))?(?:\s+standalone=(?:"(?:yes|no)"|'(?:yes|no)'))?\s*\?>$/.test(token)||root||declarationSeen||!xml.replace(/^\uFEFF/,'').startsWith(token))throw Error('xml_unsupported');declarationSeen=true;continue;}
    if(token.startsWith('<![CDATA[')){if(collect)loc+=token.slice(9,-3);else if(token.slice(9,-3).trim())throw Error('xml_unsupported');continue;}
    if(!token.startsWith('<')){const value=text(token);if(collect)loc+=value;else if(value.trim()&&(!stack.length||['urlset','sitemapindex','url','sitemap'].includes(stack.at(-1)?.name)))throw Error('xml_format');continue;}
    const closing=token.startsWith('</'),m=closing?endTag.exec(token):openTag.exec(token);
    if(!m)throw Error('xml_format');
    text(token);const qualified=m[1],name=qualified.split(':').at(-1),selfClosing=!closing&&m[3]==='/';
    if(!closing){
      const seen=new Set();
      for(const a of m[2].matchAll(/([A-Za-z_][A-Za-z0-9_.:-]*)\s*=\s*(?:"([^"]*)"|'([^']*)')/g)){
        if(seen.has(a[1]))throw Error('xml_format');seen.add(a[1]);const value=text(a[2]??a[3]);
        if(stack.length)throw Error('xml_unsupported');
        if(a[1]==='xmlns'||a[1].startsWith('xmlns:')){
          if(!['http://www.sitemaps.org/schemas/sitemap/0.9','http://www.w3.org/2001/XMLSchema-instance'].includes(value))throw Error('xml_unsupported');
          if(a[1].startsWith('xmlns:')&&['xml','xmlns'].includes(a[1].slice(6)))throw Error('xml_unsupported');
          namespaces.set(a[1]==='xmlns'?'':a[1].slice(6),value);
        }else if(a[1]!=='xsi:schemaLocation')throw Error('xml_unsupported');
      }
      if(seen.has('xsi:schemaLocation')&&namespaces.get('xsi')!=='http://www.w3.org/2001/XMLSchema-instance')throw Error('xml_unsupported');
    }
    if(qualified.includes(':')&&namespaces.get(qualified.split(':')[0])!=='http://www.sitemaps.org/schemas/sitemap/0.9')throw Error('xml_unsupported');
    if(!qualified.includes(':')&&namespaces.get('')!=='http://www.sitemaps.org/schemas/sitemap/0.9')namespaceSupported=false;
    if(closing){
      const entry=stack.pop();if(entry?.qualified!==qualified)throw Error('xml_format');
      if(['url','sitemap'].includes(name)&&entry.locs!==1)throw Error('xml_format');
      if(name==='loc'){if(!collect||!loc.trim())throw Error('xml_format');locations.push(loc.trim());entries.push({loc:loc.trim(),rawLoc});collect=false;}
      if(!stack.length)closed=true;
    }else{
      const parent=stack.at(-1);
      if(collect)throw Error('xml_format');
      if(!parent){if(root||closed||!['urlset','sitemapindex'].includes(name))throw Error('xml_format');root=name;}
      else if(['urlset','sitemapindex'].includes(parent.name)){if(name!==(parent.name==='urlset'?'url':'sitemap'))throw Error('xml_unsupported');}
      else if(['url','sitemap'].includes(parent.name)){
        if(!['loc','lastmod',...(parent.name==='url'?['changefreq','priority']:[])].includes(name))throw Error('xml_unsupported');
        if(name==='loc'){if(++parent.locs!==1)throw Error('xml_format');collect=true;loc='';rawLoc='';}
      }else throw Error('xml_unsupported');
      if(stack.length>24)throw Error('xml_limit');
      if(!selfClosing)stack.push({name,qualified,locs:0});else if(['loc','url','sitemap'].includes(name))throw Error('xml_format');else if(!parent)closed=true;
    }
  }
  if(stack.length||!root||!closed)throw Error('xml_format');
  return {kind:root,locations,entries,namespaceSupported};
}
// Legal page markers: fixed server-side patterns, booleans only. No page text leaves the check.
const LEGAL_TERMS=Object.freeze({
  pd:/персональн\S*\s+данн|personal data|პერსონალურ/i,
  operator:/оператор|controller/i,
  company:/(?:^|[^а-яё])(?:ООО|ОАО|ПАО|АО|ИП)(?![а-яё])|индивидуальн\S*\s+предпринимател|общество\s+с\s+ограниченной|\b(?:LLC|Ltd|GmbH|Inc|S\.?A\.?S?|B\.?V\.?|LLP|PLC)\b|შპს|ინდმეწარმე/i,
  inn:/ИНН[\s:№.]*\d{10}(?:\d{2})?(?!\d)/i,
  ogrn:/ОГРН(?:ИП)?[\s:№.]*\d{13}(?:\d{2})?(?!\d)/i,
  regno:/\b(?:VAT|USt-?IdNr|tax\s*(?:id|number)|registration\s*(?:no|number)|company\s*(?:no|number)|register(?:ed)?\s*(?:no|number|court)|Handelsregister|identification\s*(?:code|number))\b|საიდენტიფიკაციო|ИНН|ОГРН|БИН/i,
  email:/[a-z0-9._%+-]+@[a-z0-9-]+(?:\.[a-z0-9-]+)*\.[a-z]{2,}/i,
  phone:/\+\d[\d\s().-]{7,16}\d|(?:^|[^\d])8\s?\(?\d{3}\)?[\s-]?\d{3}[\s-]?\d{2}[\s-]?\d{2}(?!\d)/,
  address:/адрес|address|მისამართ|(?:^|\s)г\.\s?[А-ЯЁ]|(?:^|\s)ул\.\s/i,
  purposes:/цел(?:ь|и|ей|ям|ях)(?![а-яё])|purpose|მიზნ/i,
  rights:/прав[ао]\s+(?:субъект|пользовател|на\s)|права(?![а-яё])|rights|უფლებ/i,
  retention:/срок\S*\s+(?:хранени|обработк|действи)|retention|retain|storage period|შენახვ/i,
  cookies:/cookie|куки/i,
  law152:/152\s*-?\s*ФЗ|О\s+персональных\s+данных/i,
  consent:/согласи[еяю]|consent|თანხმობ/i,
  withdraw:/отзыв\S*\s+(?:\S+\s+)?согласи|отозвать|withdraw/i,
  legal_basis:/правов\S*\s+основани|основани\S*\s+(?:для\s+)?обработк|legal basis|lawful basis|article\s*6/i,
  recipients:/получател|третьим\s+лицам|третьих\s+лиц|передач\S*\s+(?:данных|персональных|третьим)|recipient|third part/i,
  complaint:/роскомнадзор|надзорн|supervisory authority|lodge a complaint|data protection authority|жалоб/i,
  site_rules:/пользовательск\S*\s+соглашени|(?:правил[а-яё]*|условия)\s+(?:пользования|использования)(?![а-яё])/i,
  user_duties:/права\s+и\s+обязанност|обязанност\S*\s+(?:пользовател|владельц)/i,
  moderation_rules:/модерац|порядок\s+мониторинга/i,
  user_appeals:/рассмотрени\S*\s+(?:обращени|жалоб)|порядок\s+(?:подачи\s+)?(?:обращени|жалоб)/i,
  gdpr:/GDPR|2016\/679|General Data Protection Regulation/i,
  offer:/оферт|договор|terms and conditions|terms of (?:sale|service|use)|условия\s+(?:продажи|использования|оказания)/i,
  price:/цен[аыуеой](?![а-яё])|стоимост|price|ფას/i,
  payment:/оплат|payment|გადახდ/i,
  delivery:/доставк|delivery|shipping|срок\S*\s+(?:исполнени|оказани|выполнени)|მიწოდებ/i,
  returns:/возврат|return|refund|დაბრუნებ/i,
  period:/\d+\s*(?:календарн\S*\s+|рабоч\S*\s+)?(?:дн(?:я|ей)|день|days?)|семи\s+дней|четырнадцати\s+дней/i,
  days14:/14\s*(?:календарн\S*\s+)?(?:дн(?:я|ей)|days?)|четырнадцати\s+дней|fourteen days/i,
  withdrawal_right:/право\s+на\s+отказ|отказ\S*\s+от\s+(?:договора|товара|услуг)|right of withdrawal|right to withdraw|withdrawal form|cancellation (?:right|policy)/i,
  refund:/возврат\S*\s+(?:денежн|средств|оплат|деньги)|refund|დაბრუნებ/i,
});
function legalPageText(body, includeFallback = true) {
  const markup = String(body || '').slice(0, 1048576);
  const source = includeFallback ? markup : markup.replace(/<noscript\b[^>]*>[\s\S]*?(?:<\/noscript\s*>|$)/gi, ' ');
  return decodeEntities(source
    .replace(/<!--[\s\S]*?(?:-->|$)/g, ' ')
    .replace(/<(script|style|template|svg)\b[^>]*>[\s\S]*?(?:<\/\1\s*>|$)/gi, ' ')
    .replace(/<[^>]*>/g, ' ').replace(/&nbsp;/gi, ' ')).replace(/\s+/g, ' ');
}

function legalTerms(body) {
  const text = legalPageText(body);
  return Object.fromEntries(Object.entries(LEGAL_TERMS).map(([key, pattern]) => [key, pattern.test(text)]));
}

async function diagnose(raw, urls, maps=[], dependencies={}) {
  const t=target(raw);if(!Array.isArray(urls)||!urls.length||urls.length>(dependencies.sitemapOnly?320:40)||!Array.isArray(maps)||maps.length>8)throw Error('invalid_request');
  urls=[...new Set(urls.map(u=>pageUrl(u,raw)))];maps=[...new Set(maps.map(u=>pageUrl(u,raw)))];
  const started=Date.now(),checkedAt=new Date(started).toISOString(),totalMs=dependencies.totalMs||30000,hopMs=dependencies.hopMs||5000;
  const resolve=dependencies.resolve||(host=>dns.lookup(host,{all:true,verbatim:true})),request=dependencies.request||requestOnce;
  let requests=0;const cache=new Map();
  async function walk(start){
    const hops=[],seen=new Set();let current=new URL(start);
    try{
      for(let hop=0;hop<6;hop++){
        pageUrl(current.href,raw);if(seen.has(current.href))throw Error('redirect_loop');seen.add(current.href);
        if (dependencies.onPublishedText && new URL(start).pathname !== '/robots.txt') {
          if (current.search || current.protocol !== 'https:') throw Error('redirect_target');
          const policy = await robots(current.origin);
          if (!policy.data || !robotsAllowed(policy.data, current.href).allowed) throw Error('robots_blocked');
        }
        if(requests>=80)throw Error('request_limit');if(Date.now()-started>=totalMs)throw Error('timeout');requests++;
        const controller=new AbortController();let timer;
        const bound=new Promise((_,reject)=>{timer=setTimeout(()=>{controller.abort();reject(Error('timeout'))},Math.min(hopMs,totalMs-(Date.now()-started)))});
        let r;try{r=await Promise.race([bound,(async()=>{const addresses=await resolve(current.hostname);if(!addresses.length||addresses.some(a=>!publicAddress(a.address)))throw Error('private_address');return request(current,addresses[0],controller.signal,{body:true,maxBytes:1048576})})()])}finally{clearTimeout(timer);controller.abort()}
        const {body,...fact}=r;hops.push(fact);
        if(r.error)throw Error(r.error);
        if([301,302,303,307,308].includes(r.code)){const next=new URL(r.location,current);pageUrl(next.href,raw);if(current.protocol==='https:'&&next.protocol!=='https:')throw Error('redirect_wrong');current=next;continue}
        return {...r,url:current.href,hops};
      }throw Error('redirect_limit');
    }catch(e){const code=['tls_invalid','redirect_loop','redirect_limit','redirect_target','redirect_wrong','private_address','timeout','request_limit'].includes(e.message)?e.message:'network';return {url:current.href,code:null,error:code,hops};}
  }
  const get=url=>{if(!cache.has(url))cache.set(url,walk(url));return cache.get(url)};
  const aggregate=items=>items.some(v=>v==='failed')?'failed':items.length&&items.every(v=>v==='passed')?'passed':'unknown';
  const usable=r=>r.code===200&&!r.error&&!r.truncated&&!r.encodingError&&(!r.headers?.encoding||r.headers.encoding==='identity');
  const issue=(code,message)=>({code,message});
  const robotsCache=dependencies.robotsCache||new Map();
  async function robots(origin){
    if(robotsCache.has(origin))return robotsCache.get(origin);
    const task=(async()=>{const r=await get(origin+'/robots.txt');let data=null;
      if(r.code===404||r.code===410)data={groups:[],sitemaps:[]};
      else if(usable(r)){try{data=robotsRules(r.body||'')}catch{}}
      return {url:r.url,code:r.code,error:r.error||'',hops:r.hops,data};})();robotsCache.set(origin,task);return task;
  }
  // Discover from actual robots/saved settings. Only /sitemap.xml is a fallback.
  if(!dependencies.pageOnly)await robots(new URL(t.url).origin);
  const initialRobots=await Promise.all(robotsCache.values());
  const queue=[...new Set([...maps,...initialRobots.flatMap(r=>r.data?.sitemaps||[])])];if(!queue.length&&!dependencies.pageOnly)queue.push(new URL('/sitemap.xml',t.url).href);
  if(dependencies.pageOnly)queue.length=0;
  const files=[],seen=new Set(),locations=new Set(),locationSources=new Map();let partial=false;
  for(let i=0;i<queue.length;i++){
    const input=queue[i];if(seen.has(input))continue;seen.add(input);
    if(files.length>=8){partial=true;break}
    let r,xml;try{pageUrl(input,raw);r=await get(input);if(!usable(r))throw Error(r.error || (r.code !== 200 ? 'sitemap_unavailable' :
        r.truncated ? 'sitemap_size_limit' : 'sitemap_encoding'));const robot=await robots(new URL(r.url).origin);if(!robot.data)throw Error('robots_unknown');for (const map of robot.data.sitemaps) if (!queue.includes(map)) queue.push(map);if(!robotsAllowed(robot.data,r.url).allowed)throw Error('sitemap_blocked');xml=sitemapFacts(r.body||'');if(!xml.namespaceSupported)throw Error('sitemap_namespace');
      let blocked=0;
      for(const entry of xml.entries){
        const value=entry.loc;
        // Resolve against the final XML URL once; never concatenate a domain or repair source paths.
        let u;try{u=pageUrl(new URL(value,r.url).href,raw)}catch{blocked++;partial=true;continue;}
        if(xml.kind==='sitemapindex')queue.push(u);else{
          locations.add(u);
          // Keep bounded proof metadata, while counting the complete parsed set.
          if(locationSources.has(u)||locationSources.size<320||urls.includes(u)||dependencies.descriptors?.some(d=>d.url===u)){
            const sources=locationSources.get(u)||[];const proof={type:'sitemap',url:r.url,loc:value,rawLoc:entry.rawLoc,resolvedUrl:u,fragmentRemoved:!!new URL(value,r.url).hash,relative:!/^https?:\/\//i.test(value)};
            if(!sources.some(s=>s.url===r.url&&s.rawLoc===entry.rawLoc)&&sources.length<320)sources.push(proof);locationSources.set(u,sources);
          }
        }
      }
      files.push({input,url:r.url,code:r.code,kind:xml.kind,entries:xml.locations.length,result:blocked?'unknown':'passed',...(blocked?{error:'outside_project_entries',blocked}:{}),hops:r.hops});
    }catch(e){const code=e.message;files.push({input,url:r?.url||input,code:r?.code??null,result:['tls_invalid','redirect_loop','redirect_limit','redirect_wrong','xml_format','sitemap_blocked'].includes(code)||code==='sitemap_unavailable'&&r?.code!=null&&r.code!==200?'failed':'unknown',error:code,hops:r?.hops||[]});}
  }
  // URLs from stored rows are candidates until publication has an actual source.
  // Names/slugs are never used to construct addresses.
  const metadata=new Map(),excluded=[],explicitExcluded=new Map((dependencies.excludedUrls||[]).map(u=>[pageUrl(u,raw),{url:pageUrl(u,raw),reason:'excluded_by_project'}]));
  for(const item of dependencies.descriptors||[]){
    if(!item||typeof item.url!=='string')continue;
    let url;try{url=pageUrl(item.url,raw)}catch{excluded.push({url:item.url,name:String(item.name||''),reason:'outside_project'});continue;}
    if(item.excludedReason){const entry={url,name:String(item.name||''),group:item.group,id:item.id,reason:item.excludedReason};excluded.push(entry);explicitExcluded.set(url,entry);continue;}
    const previous=metadata.get(url),sources=[...(previous?.sources||[]),...(Array.isArray(item.sources)?item.sources:[])];
    metadata.set(url,{url,name:String(previous?.name||item.name||url),group:previous?.group||item.group||'',id:previous?.id||item.id||'',
      indexable:previous?previous.indexable!==false||item.indexable!==false:item.indexable!==false,confirmed:!!(previous?.confirmed||item.confirmed),sources});
  }
  const known=new Map();
  const addKnown=(url,source)=>{
    const base=metadata.get(url)||{url,name:url,indexable:true,sources:[]};
    const old=known.get(url),sources=[...(old?.sources||base.sources),...(source?[source]:[])];
    known.set(url,{...base,confirmed:true,sources:[...new Map(sources.map(s=>[JSON.stringify(s),s])).values()]});
  };
  if(dependencies.discover){
    // The primary URL is explicit Passport input, not a guessed product path.
    addKnown(t.url,{type:'passport',url:t.url});known.get(t.url).indexable=true;
    for(const u of urls){const m=metadata.get(u);if(m?.confirmed)addKnown(u,m?.sources?.length?null:{type:'requested_url',url:u});}
    for(const [u,m]of metadata)if(m.confirmed)addKnown(u);
    for(const [u,sources]of locationSources){if(explicitExcluded.has(u)&&!known.has(u))continue;addKnown(u);known.get(u).sources.push(...sources);}
    for(const [u,m]of metadata)if(!known.has(u))excluded.push({...m,reason:'not_confirmed_publication'});
  }else for(const u of urls)addKnown(u,metadata.has(u)?null:{type:'requested_url',url:u});
  const applicableLocations=new Set([...locations].filter(u=>!explicitExcluded.has(u)||known.has(u)));
  const initialMapsRead = files.length > 0 && files.every(f => f.result === 'passed') && !partial;
  const knownTotal=dependencies.discover?applicableLocations.size+[...known.keys()].filter(u=>!applicableLocations.has(u)).length:known.size;
  const discovered=[...known.values()].slice(0,320);
  const comparisonTargets = dependencies.sitemapOnly ? [...new Set([...urls, ...metadata.keys()])]
    .filter(url => !explicitExcluded.has(url) && metadata.get(url)?.indexable !== false) : [];
  const candidates = comparisonTargets.filter(url => !locations.has(url) ||
    metadata.has(url) && !metadata.get(url).confirmed);
  if (dependencies.sitemapOnly) {
    // Verify missing URLs and configured targets without a fresh response
    // from step 2.1, even if their old address is listed in XML.
    urls = initialMapsRead ? candidates.slice(0, 320) : [];
    for (const url of urls) if (!known.has(url)) addKnown(url);
  } else if(dependencies.discover)urls=discovered.slice(0,40).map(p=>p.url);
  const pages=[];
  // A few workers keep the check quick, under one shared deadline/request budget.
  let cursor=0;await Promise.all(Array.from({length:Math.min(3,urls.length)},async()=>{while(cursor<urls.length){const index=cursor++,input=urls[index],r=await get(input),issues=[];let facts=null,allowed=null,legal=null;
    if(r.error)issues.push(issue(r.error,failure(r.error).message));
    else if(r.code!==200)issues.push(issue('http_error',`Страница вернула HTTP ${r.code}. Проверьте публикацию и ограничения на хостинге.`));
    else if(!usable(r))issues.push(issue('body_unavailable','Ответ обрезан, сжат или имеет неподдерживаемую кодировку. Полная проверка содержимого не выполнена.'));
    else if(!/text\/html|application\/xhtml\+xml/i.test(r.headers?.type||'')||!/<(?:html|head|body)\b/i.test(r.body||''))issues.push(issue('not_html','Получен не HTML-документ страницы. Проверьте опубликованный адрес.'));
    else{
      facts=htmlFacts(r.body,r.url,r.headers?.robots);
      const metrikaIds = dependencies.discover && input === t.url ? new Set() : null;
      const signals = dependencies.cookieSignals || metrikaIds
        ? cookieSignals(r.body, r.url, dependencies.cookieSignals ? urls.filter(url => url !== input) : [], metrikaIds)
        : null;
      if (metrikaIds) facts.metrikaCounterIds = [...metrikaIds];
      if(dependencies.cookieSignals) {
        facts.cookie=signals;
        if (index===0 && facts.cookie.banners.includes("T972") && new URL(r.url).protocol==="https:" &&
          Date.now() - started + 11000 < totalMs) {
          facts.cookie.runtime = await tildaConsentRuntime(r, dependencies);
        }
      }
      if(dependencies.legalTerms)legal=legalTerms(r.body);const robot=await robots(new URL(r.url).origin);
      if(robot.data){allowed=robotsAllowed(robot.data,r.url);if(!allowed.allowed&&known.get(input)?.indexable!==false)issues.push(issue('robots_blocked',`robots.txt запрещает обход: ${allowed.rule}. Сверьте назначение страницы перед изменением правила.`));}
      else issues.push(issue('robots_unknown','Не удалось прочитать правила robots.txt. Проверьте доступность файла и повторите.'));
      if(facts.noindex&&known.get(input)?.indexable!==false)issues.push(issue('noindex','В опубликованном HTML или X-Robots-Tag найден noindex/none. Сверьте, должна ли эта страница участвовать в поиске.'));
      if(facts.uncertain&&known.get(input)?.indexable!==false)issues.push(issue('html_uncertain','Неоднозначная HTML-разметка: проверьте SEO-настройки страницы.'));
      if(facts.canonicals.length>1&&known.get(input)?.indexable!==false)issues.push(issue('canonical_multiple','Найдено несколько canonical. Укажите один согласованный канонический URL.'));
      if(facts.canonicals.length===1&&known.get(input)?.indexable!==false){let same=false;try{const c=new URL(facts.canonicals[0]);c.hash='';same=c.href===r.url}catch{}if(!same)issues.push(issue('canonical_other','Canonical указывает на другой URL. Подтвердите назначение дубля; не меняйте правильную канонизацию.'));}
      if(new URL(r.url).protocol!=='https:')issues.push(issue('https_required','Страница доступна по HTTP без перехода на HTTPS. Используйте существующую проверку «Домен и HTTPS».'));
    }
    if (dependencies.onPublishedText && facts && allowed?.allowed && new URL(r.url).protocol === 'https:' && !new URL(r.url).search)
      dependencies.onPublishedText(input, r.url, legalPageText(r.body, false).trim().slice(0, 12000));
    const unknown=new Set(['network','timeout','private_address','redirect_target','request_limit','body_unavailable','robots_unknown','html_uncertain','canonical_other']);
    pages[index]={...known.get(input),input,url:r.url,code:r.code,available:r.code===200&&!r.error&&new URL(r.url).protocol==='https:',hops:r.hops,robots:allowed,facts,...(dependencies.legalTerms?{legal}:{}),issues,result:issues.some(i=>!unknown.has(i.code))?'failed':issues.length?'unknown':'passed'};
  }}));
  const robotRecords=await Promise.all(robotsCache.values());
  const checkedMapUrls = new Set(files.map(file => file.input));
  const declaredMapUrls = dependencies.pageOnly ? [] : [...new Set([...queue, ...robotRecords.flatMap(r => r.data?.sitemaps || [])])];
  const skippedMaps = declaredMapUrls.filter(url => !checkedMapUrls.has(url));
  const mapsRead = initialMapsRead && !skippedMaps.length;
  const sourceComplete=dependencies.pageOnly || mapsRead;
  const sitemapIssues = files.filter(file => file.result !== 'passed')
    .map(file => ({ code: file.error || 'sitemap_unavailable', url: file.input, http: file.code, result: file.result }));
  if (skippedMaps.length) sitemapIssues.push({ code: 'maps_unchecked', count: skippedMaps.length, url: skippedMaps[0], result: 'unknown' });
  if (mapsRead && !locations.size) sitemapIssues.push({ code: 'empty_sitemap', url: files[0]?.input, result: 'failed' });
  const absent = new Map();
  const sitemapExcluded = dependencies.sitemapOnly ? [...metadata.values()]
    .filter(page => page.indexable === false && !locations.has(page.url))
    .map(page => ({ code: 'service_page', url: page.url, name: page.name })) : [];
  const targetIssue = (page, code, result) => ({
    code, result, url: page.url, input: page.input, name: page.name || '',
    group: page.group || '', id: page.id || '', http: page.code ?? null, rule: page.robots?.rule || '',
    canonical: page.facts?.canonicals?.[0] || '',
  });
  if (!dependencies.pageOnly) {
    for (const page of pages) {
      if (page.indexable === false || explicitExcluded.has(page.input)) continue;
      const listedBlock = page.issues.find(issue => ['robots_blocked', 'noindex'].includes(issue.code));
      if (listedBlock && (locations.has(page.input) || locations.has(page.url))) {
        sitemapIssues.push(targetIssue(page, 'listed_' + listedBlock.code, 'failed'));
        continue;
      }
      if (page.result === 'passed') {
        if (locations.has(page.url)) continue;
        if (mapsRead) absent.set(page.url, targetIssue(page, 'url_missing', 'failed'));
      } else if (dependencies.sitemapOnly && mapsRead) {
        const cause = page.issues[0]?.code;
        let canonicalInMap = false;
        if (cause === 'canonical_other') {
          try { canonicalInMap = locations.has(pageUrl(page.facts.canonicals[0], raw)); } catch {}
        }
        if (['robots_blocked', 'noindex'].includes(cause) || canonicalInMap) {
          sitemapExcluded.push(targetIssue(page, cause, 'excluded'));
        } else sitemapIssues.push(targetIssue(page, cause || 'page_unverified', 'unknown'));
      }
    }
    if (mapsRead && dependencies.sitemapOnly && candidates.length > urls.length)
      sitemapIssues.push({ code: 'urls_unchecked', count: candidates.length - urls.length, result: 'unknown' });
  }
  const missing = [...absent.keys()];
  sitemapIssues.push(...absent.values());
  const sitemapResult = sitemapIssues.some(issue => issue.result === 'failed') ? 'failed'
    : mapsRead && !sitemapIssues.length ? 'passed' : 'unknown';
  const deferred=Math.max(0,knownTotal-pages.length),unknown=pages.filter(p=>p.result==='unknown').length+deferred;
  const coverage={version:1,total:knownTotal,checked:pages.filter(p=>p.result!=='unknown').length,available:pages.filter(p=>p.available).length,
    problems:pages.filter(p=>p.result==='failed').length,unknown,deferred,sourceComplete,
    complete:sourceComplete&&!unknown,scope:dependencies.discover?'Паспорт, подтверждённые URL GURU и прочитанные Sitemap':'Переданные URL',
    limitations:[...(!sourceComplete?['Не все источники Sitemap удалось полностью прочитать.']:[]),...(knownTotal>320?['Известный набор превышает лимит 320 URL за запуск.']:[])]};

  return {version:1,policy:PAGE_POLICY,target:t.url,checkedAt,completedAt:new Date().toISOString(),
    result:dependencies.sitemapOnly?sitemapResult:aggregate([aggregate(pages.map(p=>p.result)),sitemapResult,...(dependencies.discover?[coverage.complete?'passed':'unknown']:[])]),
    partial:pages.some(p=>p.result==='unknown')||partial||!!(dependencies.discover&&!coverage.complete),coverage,
    ...(dependencies.discover?{discovery:{pages:discovered,total:knownTotal,excluded,sourceComplete,truncated:knownTotal>discovered.length}}:{}),
    pages:dependencies.sitemapOnly?[]:pages,robots:robotRecords.map(({data,...r})=>({...r,sitemaps:data?.sitemaps||[],readable:!!data})),
    sitemap:{excludedPublications:[...explicitExcluded.values()].filter(p=>locations.has(p.url)),locations:[...locationSources].map(([url,sources])=>({url,sources})),
      totalLocations:locations.size,result:sitemapResult,files,missing,partial:!mapsRead,
      comparisonVersion:1, issues:sitemapIssues, excluded:sitemapExcluded},
    external:{status:'connection_required',reason:'В GURU нет авторизованного подключения API Яндекс Вебмастера. Индекс, обработка карт, мониторинг и позиции не получены.'},
    requests,durationMs:Date.now()-started,limits:{totalMs,maxRequests:80,maxPages:40,maxFiles:8,maxBytes:1048576,maxHops:6},
    note:'Фактические ответы опубликованных URL без cookies и браузерного кеша. Проверяется исходный HTML для GURU-Site-Check, не JavaScript после рендеринга и не ответ реальному роботу Яндекса. Отсутствие запрета не доказывает включение в поиск. XML прочитан локально; обработка Яндексом требует доступа. Большие/сжатые/неполные ответы не подтверждаются.'};
}
// Read only explicit public HTML addresses belonging to the project's website.
async function readPublishedLegalText(website, documents, dependencies = {}) {
  const scoped = new Map();
  let root;
  try { root = target(website).url; } catch { return []; }
  for (const { key, url } of [{ key: 'home', url: root }, ...documents].slice(0, 12)) {
    if (typeof key !== 'string' || !/^[a-z_]+$/.test(key)) continue;
    try {
      const address = pageUrl(url, root);
      const parsed = new URL(address);
      if (parsed.protocol !== 'https:' || parsed.search) continue;
      if (!scoped.has(address)) scoped.set(address, []);
      scoped.get(address).push(key);
    } catch { /* Ignore destinations outside the saved company website. */ }
  }
  const selected = [...scoped.keys()].slice(0, 8);
  const texts = new Map();
  await diagnose(root, selected, [], {
    ...dependencies, pageOnly: true, totalMs: 4500, hopMs: 2200,
    onPublishedText(input, url, text) { if (text) texts.set(input, { url, text }); },
  });
  return selected.flatMap(input => scoped.get(input).map(key => ({
    id: 'website.' + key, url: input, ...texts.get(input),
  })));
}

Object.assign(module.exports,{PAGE_POLICY,pageUrl,htmlFacts,robotsRules,robotsAllowed,sitemapFacts,diagnose,legalTerms,LEGAL_TERMS,readPublishedLegalText,cookieSignals,replayTildaConsent});
